use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::ScriptedCommandRunner;

#[test]
fn targets_the_tunnel_interface_when_setting_dns_servers() {
    // When
    let arguments = build_set_dns_arguments("tun3", &["10.8.0.1", "fd00::1"]);

    // Then
    assert_eq!(arguments, ["dns", "tun3", "10.8.0.1", "fd00::1"]);
}

#[test]
fn routes_every_domain_through_the_tunnel_when_setting_the_domain() {
    // When
    let arguments = build_set_domain_arguments("tun3");

    // Then
    assert_eq!(arguments, ["domain", "tun3", "~."]);
}

#[test]
fn targets_the_tunnel_interface_when_reverting() {
    // When
    let arguments = build_revert_arguments("tun3");

    // Then
    assert_eq!(arguments, ["revert", "tun3"]);
}

#[test]
fn sets_the_servers_and_routes_every_domain_to_the_tunnel_when_overriding()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let configurator = ResolvectlDns::new(Arc::clone(&runner));

    // When
    let mut dns_override = configurator.override_system_dns("tun3", &["10.8.0.1", "fd00::1"])?;

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "resolvectl dns tun3 10.8.0.1 fd00::1",
            "resolvectl domain tun3 ~."
        ]
    );
    dns_override.restore_previous_dns_configuration()?;
    Ok(())
}

#[test]
fn reverts_the_interface_when_the_override_is_dropped() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let configurator = ResolvectlDns::new(Arc::clone(&runner));
    let dns_override = configurator.override_system_dns("tun3", &["10.8.0.1", "fd00::1"])?;

    // When
    drop(dns_override);

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "resolvectl dns tun3 10.8.0.1 fd00::1",
            "resolvectl domain tun3 ~.",
            "resolvectl revert tun3"
        ]
    );
    Ok(())
}

#[test]
fn reverts_only_once_when_restored_and_then_dropped() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let configurator = ResolvectlDns::new(Arc::clone(&runner));
    let mut dns_override = configurator.override_system_dns("tun3", &["10.8.0.1", "fd00::1"])?;

    // When
    dns_override.restore_previous_dns_configuration()?;
    drop(dns_override);

    // Then
    assert_eq!(
        runner.commands_run(),
        [
            "resolvectl dns tun3 10.8.0.1 fd00::1",
            "resolvectl domain tun3 ~.",
            "resolvectl revert tun3"
        ]
    );
    Ok(())
}

#[test]
fn reverts_the_interface_and_fails_when_the_domain_update_is_rejected() {
    // Given
    let runner = Arc::new(
        ScriptedCommandRunner::new()
            .with_rejection("resolvectl domain tun3 ~.", "Interface tun3 not known"),
    );
    let configurator = ResolvectlDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("tun3", &["10.8.0.1", "fd00::1"])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("Interface tun3 not known"), "{message}");
    assert_eq!(
        runner.commands_run(),
        [
            "resolvectl dns tun3 10.8.0.1 fd00::1",
            "resolvectl domain tun3 ~.",
            "resolvectl revert tun3"
        ]
    );
}

#[test]
fn fails_without_touching_the_domain_when_the_dns_update_is_rejected() {
    // Given
    let runner = Arc::new(
        ScriptedCommandRunner::new()
            .with_rejection("resolvectl dns tun3 10.8.0.1 fd00::1", "Failed to set DNS"),
    );
    let configurator = ResolvectlDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("tun3", &["10.8.0.1", "fd00::1"])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("Failed to set DNS"), "{message}");
    assert_eq!(
        runner.commands_run(),
        ["resolvectl dns tun3 10.8.0.1 fd00::1"]
    );
}

#[test]
fn fails_before_running_any_command_when_no_server_is_given() {
    // Given
    let runner = Arc::new(ScriptedCommandRunner::new());
    let configurator = ResolvectlDns::new(Arc::clone(&runner));

    // When
    let message = configurator
        .override_system_dns("tun3", &[])
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("no servers"), "{message}");
    assert_eq!(runner.commands_run().len(), 0);
}
