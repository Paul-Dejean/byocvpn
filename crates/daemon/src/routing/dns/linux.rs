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
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

    use mockall::Sequence;

    use super::*;
    use crate::system::{
        command::MockCommandRunner,
        test_support::{expect_command, failed_output, successful_output},
    };

    const INTERFACE: &str = "tun3";
    const NEW_SERVERS: [&str; 2] = ["10.8.0.1", "fd00::1"];

    #[test]
    fn set_dns_arguments_target_the_tunnel_interface() {
        assert_eq!(
            build_set_dns_arguments(INTERFACE, &NEW_SERVERS),
            ["dns", "tun3", "10.8.0.1", "fd00::1"]
        );
    }

    #[test]
    fn domain_arguments_route_every_domain_through_the_tunnel() {
        assert_eq!(
            build_set_domain_arguments(INTERFACE),
            ["domain", "tun3", "~."]
        );
        assert_eq!(build_revert_arguments(INTERFACE), ["revert", "tun3"]);
    }

    #[test]
    fn override_sets_the_servers_and_the_domain_then_drop_reverts()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["dns", "tun3", "10.8.0.1", "fd00::1"],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["domain", "tun3", "~."],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["revert", "tun3"],
            successful_output(""),
        );
        let configurator = ResolvectlDns::new(Arc::new(runner));

        let dns_override = configurator.override_system_dns(INTERFACE, &NEW_SERVERS)?;
        drop(dns_override);
        Ok(())
    }

    #[test]
    fn restore_reverts_once_even_when_the_override_is_dropped_afterwards()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["dns", "tun3", "10.8.0.1", "fd00::1"],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["domain", "tun3", "~."],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["revert", "tun3"],
            successful_output(""),
        );
        let configurator = ResolvectlDns::new(Arc::new(runner));
        let mut dns_override = configurator.override_system_dns(INTERFACE, &NEW_SERVERS)?;

        dns_override.restore_previous_dns_configuration()?;
        drop(dns_override);
        Ok(())
    }

    #[test]
    fn a_rejected_domain_update_reverts_the_interface_and_fails() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["dns", "tun3", "10.8.0.1", "fd00::1"],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["domain", "tun3", "~."],
            failed_output("Interface tun3 not known"),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["revert", "tun3"],
            successful_output(""),
        );
        let configurator = ResolvectlDns::new(Arc::new(runner));

        let message = configurator
            .override_system_dns(INTERFACE, &NEW_SERVERS)
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("Interface tun3 not known"), "{message}");
    }

    #[test]
    fn a_rejected_dns_update_fails_without_touching_the_domain() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "resolvectl",
            &["dns", "tun3", "10.8.0.1", "fd00::1"],
            failed_output("Failed to set DNS"),
        );
        let configurator = ResolvectlDns::new(Arc::new(runner));

        let message = configurator
            .override_system_dns(INTERFACE, &NEW_SERVERS)
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("Failed to set DNS"), "{message}");
    }

    #[test]
    fn override_without_servers_is_rejected() {
        let configurator = ResolvectlDns::new(Arc::new(MockCommandRunner::new()));

        let message = configurator
            .override_system_dns(INTERFACE, &[])
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("no servers"), "{message}");
    }
}
