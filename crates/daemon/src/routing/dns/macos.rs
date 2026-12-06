use std::{
    collections::BTreeMap,
    io::{Error as IoError, ErrorKind, Result as IoResult},
    path::{Path, PathBuf},
    time::Duration,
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
const OVERRIDE_CHECK_INTERVAL: Duration = Duration::from_secs(3);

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
    vpn_dns_servers: Vec<String>,
    dns_override_active: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DnsEnforcementPlan {
    pub services_to_override: Vec<String>,
    pub original_dns_servers_by_service: DnsServersByService,
}

impl<R: CommandRunner + Clone + 'static, F: FileSystem + Clone + 'static> NetworksetupDns<R, F> {
    pub const fn new(runner: R, files: F, recovery_path: Option<PathBuf>) -> Self {
        Self {
            runner,
            files,
            recovery_path,
        }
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
                None => read_current_dns_servers(&self.runner)?,
            };
        save_original_dns_servers(
            &self.files,
            self.recovery_path.as_deref(),
            &original_dns_servers_by_service,
        );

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
            vpn_dns_servers: dns_servers.iter().map(ToString::to_string).collect(),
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
    const ENFORCEMENT_INTERVAL: Option<Duration> = Some(OVERRIDE_CHECK_INTERVAL);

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

    fn enforce_override(&mut self) -> Result<()> {
        if !self.dns_override_active {
            return Ok(());
        }
        let current_dns_servers_by_service = read_current_dns_servers(&self.runner)?;
        let plan = plan_dns_enforcement(
            &current_dns_servers_by_service,
            &self.original_dns_servers_by_service,
            &self.vpn_dns_servers,
        );
        if plan.services_to_override.is_empty() {
            return Ok(());
        }

        self.original_dns_servers_by_service = plan.original_dns_servers_by_service;
        save_original_dns_servers(
            &self.files,
            self.recovery_path.as_deref(),
            &self.original_dns_servers_by_service,
        );
        let vpn_dns_servers: Vec<&str> = self.vpn_dns_servers.iter().map(String::as_str).collect();
        for service_name in &plan.services_to_override {
            set_dns_for_service(&self.runner, service_name, Some(&vpn_dns_servers)).map_err(
                |source| TunnelError::DnsCommand {
                    command: SET_DNS_COMMAND,
                    source,
                },
            )?;
        }
        info!(services = ?plan.services_to_override, "dns override applied again");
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

pub fn plan_dns_enforcement(
    current_dns_servers_by_service: &DnsServersByService,
    original_dns_servers_by_service: &DnsServersByService,
    vpn_dns_servers: &[String],
) -> DnsEnforcementPlan {
    let mut plan = DnsEnforcementPlan {
        services_to_override: Vec::new(),
        original_dns_servers_by_service: original_dns_servers_by_service.clone(),
    };
    for (service_name, current_dns_servers) in current_dns_servers_by_service {
        if current_dns_servers.as_deref() == Some(vpn_dns_servers) {
            continue;
        }
        plan.services_to_override.push(service_name.clone());
        plan.original_dns_servers_by_service
            .insert(service_name.clone(), current_dns_servers.clone());
    }
    plan
}

fn read_current_dns_servers<R: CommandRunner>(runner: &R) -> Result<DnsServersByService> {
    let service_names = list_enabled_network_services(runner)?;
    debug!(services = ?service_names, "network services found");

    let mut dns_servers_by_service = BTreeMap::new();
    for service_name in service_names {
        let dns_servers = get_dns_servers_for_service(runner, &service_name).map_err(|source| {
            TunnelError::DnsCommand {
                command: GET_DNS_COMMAND,
                source,
            }
        })?;
        debug!(service = %service_name, ?dns_servers, "current dns servers");
        dns_servers_by_service.insert(service_name, dns_servers);
    }
    Ok(dns_servers_by_service)
}

fn list_enabled_network_services<R: CommandRunner>(runner: &R) -> Result<Vec<String>> {
    let output = runner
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

fn get_dns_servers_for_service<R: CommandRunner>(
    runner: &R,
    service_name: &str,
) -> IoResult<Option<Vec<String>>> {
    let output = runner.run(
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

fn save_original_dns_servers<F: FileSystem>(
    files: &F,
    recovery_path: Option<&Path>,
    original_dns_servers_by_service: &DnsServersByService,
) {
    let Some(recovery_path) = recovery_path else {
        warn!("no dns recovery file, the original dns servers are only kept in memory");
        return;
    };
    let saved = serde_json::to_string(original_dns_servers_by_service)
        .map_err(IoError::other)
        .and_then(|json| files.write(&recovery_path.to_string_lossy(), &json));
    if let Err(error) = saved {
        warn!(%error, path = %recovery_path.display(), "failed to save the original dns servers");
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
    let mut failures = Vec::new();
    for (service_name, original) in dns_servers_by_service {
        let restored: Option<Vec<&str>> = original
            .as_ref()
            .map(|servers| servers.iter().map(String::as_str).collect());
        if let Err(error) = set_dns_for_service(runner, service_name, restored.as_deref()) {
            failures.push(error.to_string());
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(IoError::other(failures.join("; ")))
    }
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
