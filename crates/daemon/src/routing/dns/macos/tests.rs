use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::ScriptedCommandRunner;

#[test]
fn skips_the_header_and_disabled_services_when_listing_services() {
    // When
    let services = parse_network_services(
        "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Thunderbolt Bridge\niPhone USB\n",
    );

    // Then
    assert_eq!(services, ["Wi-Fi", "iPhone USB"]);
}

#[test]
fn reads_no_servers_when_the_service_has_none_set() {
    // When
    let servers = parse_dns_servers("There aren't any DNS Servers set on iPhone USB.\n");

    // Then
    assert_eq!(servers, None);
}

#[test]
fn reads_each_server_when_the_service_lists_them() {
    // When
    let servers = parse_dns_servers("1.1.1.1\n8.8.8.8\n");

    // Then
    assert_eq!(
        servers,
        Some(vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()])
    );
}

#[test]
fn lists_the_servers_when_setting_them_on_a_service() {
    // When
    let arguments = build_set_dns_arguments("Wi-Fi", Some(&["10.8.0.1", "fd00::1"]));

    // Then
    assert_eq!(
        arguments,
        ["-setdnsservers", "Wi-Fi", "10.8.0.1", "fd00::1"]
    );
}

#[test]
fn uses_the_empty_keyword_when_the_server_list_is_empty() {
    // When
    let arguments = build_set_dns_arguments("Wi-Fi", Some(&[]));

    // Then
    assert_eq!(arguments, ["-setdnsservers", "Wi-Fi", "Empty"]);
}

#[test]
fn uses_the_empty_keyword_when_the_service_had_no_servers() {
    // When
    let arguments = build_set_dns_arguments("Wi-Fi", None);

    // Then
    assert_eq!(arguments, ["-setdnsservers", "Wi-Fi", "Empty"]);
}

fn build_runner_with_two_services() -> ScriptedCommandRunner {
    ScriptedCommandRunner::new()
        .with_output(
            "networksetup -listallnetworkservices",
            "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Thunderbolt Bridge\niPhone USB\n",
        )
        .with_output("networksetup -getdnsservers Wi-Fi", "1.1.1.1\n8.8.8.8\n")
        .with_output(
            "networksetup -getdnsservers iPhone USB",
            "There aren't any DNS Servers set on iPhone USB.\n",
        )
}

#[test]
fn sets_the_new_servers_on_every_enabled_service_when_overriding()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let configurator = NetworksetupDns::new(Arc::clone(&runner));

    // When
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1 fd00::1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1 fd00::1",
        ]
    );
    dns_override.restore_previous_dns_configuration()?;
    Ok(())
}

#[test]
fn restores_the_servers_each_service_had_when_the_override_is_dropped()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let configurator = NetworksetupDns::new(Arc::clone(&runner));
    let dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // When
    drop(dns_override);

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1 fd00::1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1 fd00::1",
            "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
            "networksetup -setdnsservers iPhone USB Empty",
        ]
    );
    Ok(())
}

#[test]
fn restores_only_once_when_restored_and_then_dropped() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let configurator = NetworksetupDns::new(Arc::clone(&runner));
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // When
    dns_override.restore_previous_dns_configuration()?;
    drop(dns_override);

    // Then
    assert_eq!(runner.commands_run().len(), 7);
    Ok(())
}

#[test]
fn changes_no_service_when_a_dns_lookup_fails() {
    // Given
    let runner = Arc::new(
        ScriptedCommandRunner::new()
            .with_output(
                "networksetup -listallnetworkservices",
                "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\niPhone USB\n",
            )
            .with_output("networksetup -getdnsservers Wi-Fi", "1.1.1.1\n8.8.8.8\n")
            .with_rejection(
                "networksetup -getdnsservers iPhone USB",
                "iPhone USB is not a recognized network service",
            ),
    );
    let configurator = NetworksetupDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("utun7", &["10.8.0.1", "fd00::1"])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("networksetup -getdnsservers"), "{message}");
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
        ]
    );
}

#[test]
fn fails_when_the_service_listing_is_rejected() {
    // Given
    let runner = Arc::new(
        ScriptedCommandRunner::new()
            .with_rejection("networksetup -listallnetworkservices", "permission denied"),
    );
    let configurator = NetworksetupDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("utun7", &["10.8.0.1", "fd00::1"])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("permission denied"), "{message}");
}

#[test]
fn fails_before_running_any_command_when_no_server_is_given() {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let configurator = NetworksetupDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("utun7", &[])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("no servers"), "{message}");
    assert_eq!(runner.commands_run().len(), 0);
}
