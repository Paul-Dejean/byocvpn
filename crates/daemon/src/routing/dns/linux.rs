use std::io::{Error as IoError, Result as IoResult};

use byocvpn_core::error::{Result, TunnelError};
use tracing::{debug, warn};

use super::{DnsConfigurator, DnsOverride};
use crate::system::command::CommandRunner;

const RESOLVECTL_COMMAND: &str = "resolvectl";
const SET_DNS_COMMAND: &str = "resolvectl dns";
const SET_DOMAIN_COMMAND: &str = "resolvectl domain";
const ROUTE_ALL_DOMAINS: &str = "~.";

#[derive(Debug)]
pub struct ResolvectlDns<R> {
    runner: R,
}

#[derive(Debug)]
pub struct ResolvectlDnsOverride<R: CommandRunner> {
    runner: R,
    interface_name: String,
    dns_override_active: bool,
}

impl<R: CommandRunner + Clone + 'static> ResolvectlDns<R> {
    pub const fn new(runner: R) -> Self {
        Self { runner }
    }

    fn run_resolvectl(&self, command: &'static str, arguments: &[String]) -> Result<()> {
        let output = self
            .runner
            .run(RESOLVECTL_COMMAND, arguments)
            .map_err(|source| TunnelError::DnsCommand { command, source })?;
        if !output.is_success() {
            return Err(TunnelError::DnsCommandRejected {
                command,
                status: output.status,
                stderr: output.stderr,
            }
            .into());
        }
        Ok(())
    }
}

impl<R: CommandRunner + Clone + 'static> DnsConfigurator for ResolvectlDns<R> {
    type Override = ResolvectlDnsOverride<R>;

    fn override_system_dns(
        &self,
        interface_name: &str,
        dns_servers: &[&str],
    ) -> Result<Self::Override> {
        if dns_servers.is_empty() {
            return Err(TunnelError::NoDnsServers.into());
        }

        self.run_resolvectl(
            SET_DNS_COMMAND,
            &build_set_dns_arguments(interface_name, dns_servers),
        )?;
        if let Err(error) = self.run_resolvectl(
            SET_DOMAIN_COMMAND,
            &build_set_domain_arguments(interface_name),
        ) {
            if let Err(revert_error) = revert_interface(&self.runner, interface_name) {
                warn!(error = %revert_error, interface = %interface_name, "dns not reverted after a failed domain update");
            }
            return Err(error);
        }
        debug!(interface = %interface_name, ?dns_servers, "dns configured on the tunnel interface");

        Ok(ResolvectlDnsOverride {
            runner: self.runner.clone(),
            interface_name: interface_name.to_string(),
            dns_override_active: true,
        })
    }

    fn recover_interrupted_override(&self) -> IoResult<()> {
        Ok(())
    }
}

impl<R: CommandRunner> DnsOverride for ResolvectlDnsOverride<R> {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()> {
        if !self.dns_override_active {
            return Ok(());
        }
        revert_interface(&self.runner, &self.interface_name)?;
        self.dns_override_active = false;
        debug!(interface = %self.interface_name, "dns reverted on the tunnel interface");
        Ok(())
    }
}

impl<R: CommandRunner> Drop for ResolvectlDnsOverride<R> {
    fn drop(&mut self) {
        if let Err(error) = self.restore_previous_dns_configuration() {
            warn!(%error, "failed to restore dns on drop");
        }
    }
}

pub fn build_set_dns_arguments(interface_name: &str, dns_servers: &[&str]) -> Vec<String> {
    let mut arguments = vec!["dns".to_string(), interface_name.to_string()];
    arguments.extend(dns_servers.iter().map(ToString::to_string));
    arguments
}

pub fn build_set_domain_arguments(interface_name: &str) -> Vec<String> {
    vec![
        "domain".to_string(),
        interface_name.to_string(),
        ROUTE_ALL_DOMAINS.to_string(),
    ]
}

fn revert_interface<R: CommandRunner>(runner: &R, interface_name: &str) -> IoResult<()> {
    let output = runner.run(RESOLVECTL_COMMAND, &build_revert_arguments(interface_name))?;
    if !output.is_success() {
        return Err(IoError::other(format!(
            "resolvectl revert {interface_name} failed: {}",
            output.stderr
        )));
    }
    Ok(())
}

pub fn build_revert_arguments(interface_name: &str) -> Vec<String> {
    vec!["revert".to_string(), interface_name.to_string()]
}

#[cfg(test)]
mod tests;
