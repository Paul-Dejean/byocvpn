use std::{
    collections::BTreeMap,
    io::{Error as IoError, Result as IoResult},
};

use byocvpn_core::error::{Result, TunnelError};
use tracing::{debug, warn};

use super::{DnsConfigurator, DnsOverride};
use crate::system::command::{CommandRunner, build_arguments};

const NETWORKSETUP_COMMAND: &str = "networksetup";
const LIST_SERVICES_COMMAND: &str = "networksetup -listallnetworkservices";
const GET_DNS_COMMAND: &str = "networksetup -getdnsservers";
const SET_DNS_COMMAND: &str = "networksetup -setdnsservers";
const NO_DNS_SERVERS_MARKER: &str = "aren't any DNS Servers set";
const CLEAR_DNS_ARGUMENT: &str = "Empty";

#[derive(Debug)]
pub struct NetworksetupDns<R> {
    runner: R,
}

#[derive(Debug)]
pub struct NetworksetupDnsOverride<R: CommandRunner> {
    runner: R,
    original_dns_servers_by_service: BTreeMap<String, Option<Vec<String>>>,
    dns_override_active: bool,
}

impl<R: CommandRunner + Clone + 'static> NetworksetupDns<R> {
    pub const fn new(runner: R) -> Self {
        Self { runner }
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

impl<R: CommandRunner + Clone + 'static> DnsConfigurator for NetworksetupDns<R> {
    type Override = NetworksetupDnsOverride<R>;

    fn override_system_dns(
        &self,
        _interface_name: &str,
        dns_servers: &[&str],
    ) -> Result<Self::Override> {
        if dns_servers.is_empty() {
            return Err(TunnelError::NoDnsServers.into());
        }

        let service_names = self.list_enabled_network_services()?;
        debug!(services = ?service_names, "network services found");

        let mut original_dns_servers_by_service = BTreeMap::new();
        for service_name in &service_names {
            let original = self
                .get_dns_servers_for_service(service_name)
                .map_err(|source| TunnelError::DnsCommand {
                    command: GET_DNS_COMMAND,
                    source,
                })?;
            debug!(service = %service_name, ?original, "original dns servers");
            original_dns_servers_by_service.insert(service_name.clone(), original);
        }

        for service_name in &service_names {
            set_dns_for_service(&self.runner, service_name, Some(dns_servers)).map_err(
                |source| TunnelError::DnsCommand {
                    command: SET_DNS_COMMAND,
                    source,
                },
            )?;
        }

        Ok(NetworksetupDnsOverride {
            runner: self.runner.clone(),
            original_dns_servers_by_service,
            dns_override_active: true,
        })
    }
}

impl<R: CommandRunner> DnsOverride for NetworksetupDnsOverride<R> {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()> {
        if !self.dns_override_active {
            return Ok(());
        }
        for (service_name, original) in &self.original_dns_servers_by_service {
            let restored: Option<Vec<&str>> = original
                .as_ref()
                .map(|servers| servers.iter().map(String::as_str).collect());
            set_dns_for_service(&self.runner, service_name, restored.as_deref())?;
        }
        self.dns_override_active = false;
        debug!("dns restored on every network service");
        Ok(())
    }
}

impl<R: CommandRunner> Drop for NetworksetupDnsOverride<R> {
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
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

    use mockall::Sequence;

    use super::*;
    use crate::system::{
        command::MockCommandRunner,
        test_support::{expect_command, failed_output, successful_output},
    };

    const INTERFACE: &str = "utun7";
    const SERVICE_LISTING: &str = "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Thunderbolt Bridge\niPhone USB\n";
    const WIFI_UNCHANGED: &str = "1.1.1.1\n8.8.8.8\n";
    const IPHONE_UNSET: &str = "There aren't any DNS Servers set on iPhone USB.\n";
    const NEW_SERVERS: [&str; 2] = ["10.8.0.1", "fd00::1"];

    fn expect_originals_read(runner: &mut MockCommandRunner, sequence: &mut Sequence) {
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-listallnetworkservices"],
            successful_output(SERVICE_LISTING),
        );
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-getdnsservers", "Wi-Fi"],
            successful_output(WIFI_UNCHANGED),
        );
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-getdnsservers", "iPhone USB"],
            successful_output(IPHONE_UNSET),
        );
    }

    fn expect_new_servers_set(runner: &mut MockCommandRunner, sequence: &mut Sequence) {
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-setdnsservers", "Wi-Fi", "10.8.0.1", "fd00::1"],
            successful_output(""),
        );
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-setdnsservers", "iPhone USB", "10.8.0.1", "fd00::1"],
            successful_output(""),
        );
    }

    fn expect_originals_restored(runner: &mut MockCommandRunner, sequence: &mut Sequence) {
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-setdnsservers", "Wi-Fi", "1.1.1.1", "8.8.8.8"],
            successful_output(""),
        );
        expect_command(
            runner,
            sequence,
            "networksetup",
            &["-setdnsservers", "iPhone USB", "Empty"],
            successful_output(""),
        );
    }

    #[test]
    fn service_listing_skips_the_header_and_disabled_services() {
        assert_eq!(
            parse_network_services(SERVICE_LISTING),
            ["Wi-Fi", "iPhone USB"]
        );
    }

    #[test]
    fn dns_listing_distinguishes_unset_from_servers() {
        assert_eq!(parse_dns_servers(IPHONE_UNSET), None);
        assert_eq!(
            parse_dns_servers(WIFI_UNCHANGED),
            Some(vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()])
        );
    }

    #[test]
    fn set_arguments_use_the_empty_keyword_to_clear() {
        assert_eq!(
            build_set_dns_arguments("Wi-Fi", Some(&NEW_SERVERS)),
            ["-setdnsservers", "Wi-Fi", "10.8.0.1", "fd00::1"]
        );
        assert_eq!(
            build_set_dns_arguments("Wi-Fi", Some(&[])),
            ["-setdnsservers", "Wi-Fi", "Empty"]
        );
        assert_eq!(
            build_set_dns_arguments("Wi-Fi", None),
            ["-setdnsservers", "Wi-Fi", "Empty"]
        );
    }

    #[test]
    fn override_reads_the_originals_sets_every_enabled_service_and_drop_restores_them()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_originals_read(&mut runner, &mut sequence);
        expect_new_servers_set(&mut runner, &mut sequence);
        expect_originals_restored(&mut runner, &mut sequence);
        let configurator = NetworksetupDns::new(Arc::new(runner));

        let dns_override = configurator.override_system_dns(INTERFACE, &NEW_SERVERS)?;
        drop(dns_override);
        Ok(())
    }

    #[test]
    fn restore_runs_once_even_when_the_override_is_dropped_afterwards()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_originals_read(&mut runner, &mut sequence);
        expect_new_servers_set(&mut runner, &mut sequence);
        expect_originals_restored(&mut runner, &mut sequence);
        let configurator = NetworksetupDns::new(Arc::new(runner));
        let mut dns_override = configurator.override_system_dns(INTERFACE, &NEW_SERVERS)?;

        dns_override.restore_previous_dns_configuration()?;
        drop(dns_override);
        Ok(())
    }

    #[test]
    fn a_failed_lookup_changes_no_service() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "networksetup",
            &["-listallnetworkservices"],
            successful_output(SERVICE_LISTING),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "networksetup",
            &["-getdnsservers", "Wi-Fi"],
            successful_output(WIFI_UNCHANGED),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "networksetup",
            &["-getdnsservers", "iPhone USB"],
            failed_output("iPhone USB is not a recognized network service"),
        );
        let configurator = NetworksetupDns::new(Arc::new(runner));

        let message = configurator
            .override_system_dns(INTERFACE, &NEW_SERVERS)
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("networksetup -getdnsservers"), "{message}");
    }

    #[test]
    fn a_rejected_service_listing_fails_the_override() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "networksetup",
            &["-listallnetworkservices"],
            failed_output("permission denied"),
        );
        let configurator = NetworksetupDns::new(Arc::new(runner));

        let message = configurator
            .override_system_dns(INTERFACE, &NEW_SERVERS)
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("permission denied"), "{message}");
    }

    #[test]
    fn override_without_servers_is_rejected() {
        let configurator = NetworksetupDns::new(Arc::new(MockCommandRunner::new()));

        let message = configurator
            .override_system_dns(INTERFACE, &[])
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("no servers"), "{message}");
    }
}
