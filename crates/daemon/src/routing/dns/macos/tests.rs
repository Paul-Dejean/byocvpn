use std::{error::Error as StdError, path::PathBuf, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::{InMemoryFileSystem, ScriptedCommandRunner};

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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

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
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::new(InMemoryFileSystem::new()),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    let message = configurator
        .override_system_dns("utun7", &[])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("no servers"), "{message}");
    assert_eq!(runner.commands_run().len(), 0);
}

#[test]
fn saves_the_original_servers_to_the_recovery_file_when_overriding()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    let _dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // Then
    assert_eq!(
        files.content_of("/state/dns-recovery.json"),
        Some(r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#.to_string())
    );
    Ok(())
}

#[test]
fn removes_the_recovery_file_when_the_override_is_restored() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // When
    dns_override.restore_previous_dns_configuration()?;

    // Then
    assert_eq!(files.content_of("/state/dns-recovery.json"), None);
    Ok(())
}

#[test]
fn restores_the_saved_servers_when_recovering_an_interrupted_override()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let files = Arc::new(InMemoryFileSystem::new().with_file(
        "/state/dns-recovery.json",
        r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#,
    ));
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    configurator.recover_interrupted_override()?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
            "networksetup -setdnsservers iPhone USB Empty",
        ]
    );
    Ok(())
}

#[test]
fn removes_the_recovery_file_when_an_interrupted_override_is_recovered()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let files = Arc::new(InMemoryFileSystem::new().with_file(
        "/state/dns-recovery.json",
        r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#,
    ));
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    configurator.recover_interrupted_override()?;

    // Then
    assert_eq!(files.content_of("/state/dns-recovery.json"), None);
    Ok(())
}

#[test]
fn runs_no_command_when_recovering_and_no_override_was_interrupted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    configurator.recover_interrupted_override()?;

    // Then
    assert_eq!(runner.commands_run().len(), 0);
    Ok(())
}

#[test]
fn keeps_the_recovery_file_when_a_saved_server_cannot_be_restored() {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new().with_rejection(
        "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
        "Wi-Fi is not a recognized network service",
    ));
    let files = Arc::new(InMemoryFileSystem::new().with_file(
        "/state/dns-recovery.json",
        r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#,
    ));
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    let message = configurator
        .recover_interrupted_override()
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(
        message.contains("not a recognized network service"),
        "{message}"
    );
    assert_eq!(
        files.content_of("/state/dns-recovery.json"),
        Some(r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#.to_string())
    );
}

#[test]
fn restores_the_servers_saved_before_the_crash_when_overriding_again_after_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let files = Arc::new(InMemoryFileSystem::new().with_file(
        "/state/dns-recovery.json",
        r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"]}"#,
    ));
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;

    // When
    drop(dns_override);

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
        ]
    );
    Ok(())
}

#[test]
fn sets_the_vpn_servers_on_a_service_when_it_appears_while_overridden()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;
    runner.change_output("networksetup -getdnsservers Wi-Fi", "10.8.0.1\n");
    runner.change_output("networksetup -getdnsservers iPhone USB", "10.8.0.1\n");
    runner.change_output(
        "networksetup -listallnetworkservices",
        "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\niPhone USB\nUSB LAN\n",
    );
    runner.change_output(
        "networksetup -getdnsservers USB LAN",
        "There aren't any DNS Servers set on USB LAN.\n",
    );

    // When
    dns_override.enforce_override()?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1",
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -getdnsservers USB LAN",
            "networksetup -setdnsservers USB LAN 10.8.0.1",
        ]
    );
    Ok(())
}

#[test]
fn saves_the_servers_of_a_service_to_the_recovery_file_when_it_appears_while_overridden()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;
    runner.change_output("networksetup -getdnsservers Wi-Fi", "10.8.0.1\n");
    runner.change_output("networksetup -getdnsservers iPhone USB", "10.8.0.1\n");
    runner.change_output(
        "networksetup -listallnetworkservices",
        "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\niPhone USB\nUSB LAN\n",
    );
    runner.change_output(
        "networksetup -getdnsservers USB LAN",
        "There aren't any DNS Servers set on USB LAN.\n",
    );

    // When
    dns_override.enforce_override()?;

    // Then
    assert_eq!(
        files.content_of("/state/dns-recovery.json"),
        Some(r#"{"USB LAN":null,"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#.to_string())
    );
    Ok(())
}

#[test]
fn sets_the_vpn_servers_again_when_a_service_was_changed_while_overridden()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;
    runner.change_output("networksetup -getdnsservers Wi-Fi", "9.9.9.9\n");
    runner.change_output("networksetup -getdnsservers iPhone USB", "10.8.0.1\n");

    // When
    dns_override.enforce_override()?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1",
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
        ]
    );
    Ok(())
}

#[test]
fn restores_the_servers_set_while_overridden_when_a_service_was_changed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;
    runner.change_output("networksetup -getdnsservers Wi-Fi", "9.9.9.9\n");
    runner.change_output("networksetup -getdnsservers iPhone USB", "10.8.0.1\n");
    dns_override.enforce_override()?;

    // When
    dns_override.restore_previous_dns_configuration()?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1",
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers Wi-Fi 9.9.9.9",
            "networksetup -setdnsservers iPhone USB Empty",
        ]
    );
    Ok(())
}

#[test]
fn sets_no_server_when_every_service_still_has_the_vpn_servers() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );
    let mut dns_override = configurator.override_system_dns("utun7", &["10.8.0.1"])?;
    runner.change_output("networksetup -getdnsservers Wi-Fi", "10.8.0.1\n");
    runner.change_output("networksetup -getdnsservers iPhone USB", "10.8.0.1\n");

    // When
    dns_override.enforce_override()?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
            "networksetup -setdnsservers Wi-Fi 10.8.0.1",
            "networksetup -setdnsservers iPhone USB 10.8.0.1",
            "networksetup -listallnetworkservices",
            "networksetup -getdnsservers Wi-Fi",
            "networksetup -getdnsservers iPhone USB",
        ]
    );
    Ok(())
}

#[test]
fn restores_the_other_services_when_one_cannot_be_restored() {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new().with_rejection(
        "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
        "Wi-Fi is not a recognized network service",
    ));
    let files = Arc::new(InMemoryFileSystem::new().with_file(
        "/state/dns-recovery.json",
        r#"{"Wi-Fi":["1.1.1.1","8.8.8.8"],"iPhone USB":null}"#,
    ));
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    let message = configurator
        .recover_interrupted_override()
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(
        message.contains("not a recognized network service"),
        "{message}"
    );
    assert_eq!(
        runner.commands_run(),
        [
            "networksetup -setdnsservers Wi-Fi 1.1.1.1 8.8.8.8",
            "networksetup -setdnsservers iPhone USB Empty",
        ]
    );
}

#[test]
fn recovery_file_is_private_when_overriding() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(build_runner_with_two_services());
    let files = Arc::new(InMemoryFileSystem::new());
    let configurator = NetworksetupDns::new(
        Arc::clone(&runner),
        Arc::clone(&files),
        Some(PathBuf::from("/state/dns-recovery.json")),
    );

    // When
    let _dns_override = configurator.override_system_dns("utun7", &["10.8.0.1", "fd00::1"])?;

    // Then
    assert!(files.is_private("/state/dns-recovery.json"));
    Ok(())
}
