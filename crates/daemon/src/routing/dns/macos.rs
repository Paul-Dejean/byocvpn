use std::{
    collections::BTreeMap,
    io::{Error as IoError, ErrorKind, Result as IoResult},
    path::{Path, PathBuf},
};

use byocvpn_core::error::{Result, TunnelError};
use tracing::{debug, info, warn};

use super::{DnsConfigurator, DnsOverride};
use crate::system::{
    command::{CommandRunner, build_arguments},
    files::FileSystem,
};

const NETWORKSETUP_COMMAND: &str = "networksetup";
const LIST_SERVICES_COMMAND: &str = "networksetup -listallnetworkservices";
const GET_DNS_COMMAND: &str = "networksetup -getdnsservers";
const SET_DNS_COMMAND: &str = "networksetup -setdnsservers";
const NO_DNS_SERVERS_MARKER: &str = "aren't any DNS Servers set";
const CLEAR_DNS_ARGUMENT: &str = "Empty";

pub type DnsServersByService = BTreeMap<String, Option<Vec<String>>>;

#[derive(Debug)]
pub struct NetworksetupDns<R, F> {
    runner: R,
    files: F,
    recovery_path: Option<PathBuf>,
}

#[derive(Debug)]
pub struct NetworksetupDnsOverride<R: CommandRunner, F: FileSystem> {
    runner: R,
    files: F,
    recovery_path: Option<PathBuf>,
    original_dns_servers_by_service: DnsServersByService,
    dns_override_active: bool,
}

impl<R: CommandRunner + Clone + 'static, F: FileSystem + Clone + 'static> NetworksetupDns<R, F> {
    pub const fn new(runner: R, files: F, recovery_path: Option<PathBuf>) -> Self {
        Self {
            runner,
            files,
            recovery_path,
        }
    }

    fn read_current_dns_servers(&self) -> Result<DnsServersByService> {
        let service_names = self.list_enabled_network_services()?;
        debug!(services = ?service_names, "network services found");

        let mut dns_servers_by_service = BTreeMap::new();
        for service_name in service_names {
            let dns_servers =
                self.get_dns_servers_for_service(&service_name)
                    .map_err(|source| TunnelError::DnsCommand {
                        command: GET_DNS_COMMAND,
                        source,
                    })?;
            debug!(service = %service_name, ?dns_servers, "original dns servers");
            dns_servers_by_service.insert(service_name, dns_servers);
        }
        Ok(dns_servers_by_service)
    }

    fn save_original_dns_servers(&self, original_dns_servers_by_service: &DnsServersByService) {
        let Some(recovery_path) = self.recovery_path.as_deref() else {
            warn!("no dns recovery file, the original dns servers are only kept in memory");
            return;
        };
        let saved = serde_json::to_string(original_dns_servers_by_service)
            .map_err(IoError::other)
            .and_then(|json| self.files.write(&recovery_path.to_string_lossy(), &json));
        if let Err(error) = saved {
            warn!(%error, path = %recovery_path.display(), "failed to save the original dns servers");
        }
    }

    fn list_enabled_network_services(&self) -> Result<Vec<String>> {
        let output = self
            .runner
            .run(
                NETWORKSETUP_COMMAND,
                &build_arguments(&["-listallnetworkservices"]),
            )
            .map_err(|source| TunnelError::DnsCommand {
                command: LIST_SERVICES_COMMAND,
                source,
            })?;
        if !output.is_success() {
            return Err(TunnelError::DnsCommandRejected {
                command: LIST_SERVICES_COMMAND,
                status: output.status,
                stderr: output.stderr,
            }
            .into());
        }
        Ok(parse_network_services(&output.stdout))
    }

    fn get_dns_servers_for_service(&self, service_name: &str) -> IoResult<Option<Vec<String>>> {
        let output = self.runner.run(
            NETWORKSETUP_COMMAND,
            &build_arguments(&["-getdnsservers", service_name]),
        )?;
        if !output.is_success() {
            return Err(IoError::other(format!(
                "{GET_DNS_COMMAND} {service_name} failed: {}",
                output.stderr
            )));
        }
        Ok(parse_dns_servers(&output.stdout))
    }
}

impl<R: CommandRunner + Clone + 'static, F: FileSystem + Clone + 'static> DnsConfigurator
    for NetworksetupDns<R, F>
{
    type Override = NetworksetupDnsOverride<R, F>;

    fn override_system_dns(
        &self,
        _interface_name: &str,
        dns_servers: &[&str],
    ) -> Result<Self::Override> {
        if dns_servers.is_empty() {
            return Err(TunnelError::NoDnsServers.into());
        }

        let original_dns_servers_by_service =
            match read_saved_dns_servers(&self.files, self.recovery_path.as_deref()) {
                Some(saved_dns_servers_by_service) => saved_dns_servers_by_service,
                None => self.read_current_dns_servers()?,
            };
        self.save_original_dns_servers(&original_dns_servers_by_service);

        for service_name in original_dns_servers_by_service.keys() {
            set_dns_for_service(&self.runner, service_name, Some(dns_servers)).map_err(
                |source| TunnelError::DnsCommand {
                    command: SET_DNS_COMMAND,
                    source,
                },
            )?;
        }

        Ok(NetworksetupDnsOverride {
            runner: self.runner.clone(),
            files: self.files.clone(),
            recovery_path: self.recovery_path.clone(),
            original_dns_servers_by_service,
            dns_override_active: true,
        })
    }

    fn recover_interrupted_override(&self) -> IoResult<()> {
        let Some(saved_dns_servers_by_service) =
            read_saved_dns_servers(&self.files, self.recovery_path.as_deref())
        else {
            return Ok(());
        };
        restore_dns_servers(&self.runner, &saved_dns_servers_by_service)?;
        remove_recovery_file(&self.files, self.recovery_path.as_deref());
        info!("dns restored after an interrupted session");
        Ok(())
    }
}

impl<R: CommandRunner, F: FileSystem> DnsOverride for NetworksetupDnsOverride<R, F> {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()> {
        if !self.dns_override_active {
            return Ok(());
        }
        restore_dns_servers(&self.runner, &self.original_dns_servers_by_service)?;
        remove_recovery_file(&self.files, self.recovery_path.as_deref());
        self.dns_override_active = false;
        debug!("dns restored on every network service");
        Ok(())
    }
}

impl<R: CommandRunner, F: FileSystem> Drop for NetworksetupDnsOverride<R, F> {
    fn drop(&mut self) {
        if let Err(error) = self.restore_previous_dns_configuration() {
            warn!(%error, "failed to restore dns on drop");
        }
    }
}

pub fn parse_network_services(listing: &str) -> Vec<String> {
    listing
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('*'))
        .map(ToString::to_string)
        .collect()
}

pub fn parse_dns_servers(output: &str) -> Option<Vec<String>> {
    if output.contains(NO_DNS_SERVERS_MARKER) {
        return None;
    }
    Some(
        output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect(),
    )
}

fn read_saved_dns_servers<F: FileSystem>(
    files: &F,
    recovery_path: Option<&Path>,
) -> Option<DnsServersByService> {
    let recovery_path = recovery_path?;
    let json = match files.read_to_string(&recovery_path.to_string_lossy()) {
        Ok(json) => json,
        Err(error) if error.kind() == ErrorKind::NotFound => return None,
        Err(error) => {
            warn!(%error, path = %recovery_path.display(), "failed to read the dns recovery file");
            return None;
        }
    };
    match serde_json::from_str(&json) {
        Ok(saved_dns_servers_by_service) => Some(saved_dns_servers_by_service),
        Err(error) => {
            warn!(%error, path = %recovery_path.display(), "ignoring unreadable dns recovery file");
            None
        }
    }
}

fn restore_dns_servers<R: CommandRunner>(
    runner: &R,
    dns_servers_by_service: &DnsServersByService,
) -> IoResult<()> {
    for (service_name, original) in dns_servers_by_service {
        let restored: Option<Vec<&str>> = original
            .as_ref()
            .map(|servers| servers.iter().map(String::as_str).collect());
        set_dns_for_service(runner, service_name, restored.as_deref())?;
    }
    Ok(())
}

fn remove_recovery_file<F: FileSystem>(files: &F, recovery_path: Option<&Path>) {
    let Some(recovery_path) = recovery_path else {
        return;
    };
    match files.remove_file(&recovery_path.to_string_lossy()) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            warn!(%error, path = %recovery_path.display(), "failed to remove the dns recovery file");
        }
    }
}

fn set_dns_for_service<R: CommandRunner>(
    runner: &R,
    service_name: &str,
    dns_servers: Option<&[&str]>,
) -> IoResult<()> {
    let arguments = build_set_dns_arguments(service_name, dns_servers);
    let output = runner.run(NETWORKSETUP_COMMAND, &arguments)?;
    if !output.is_success() {
        return Err(IoError::other(format!(
            "{SET_DNS_COMMAND} {service_name} failed: {}",
            output.stderr
        )));
    }
    Ok(())
}

pub fn build_set_dns_arguments(service_name: &str, dns_servers: Option<&[&str]>) -> Vec<String> {
    let mut arguments = vec!["-setdnsservers".to_string(), service_name.to_string()];
    match dns_servers {
        Some(servers) if !servers.is_empty() => {
            arguments.extend(servers.iter().map(ToString::to_string));
        }
        _ => arguments.push(CLEAR_DNS_ARGUMENT.to_string()),
    }
    arguments
}

#[cfg(test)]
mod tests;
