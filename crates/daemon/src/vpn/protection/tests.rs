use std::{
    error::Error as StdError,
    net::{IpAddr, Ipv4Addr},
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::{InMemoryFileSystem, InMemoryFirewall};

fn build_passage() -> TunnelPassage {
    TunnelPassage {
        server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        interface_name: "utun7".to_string(),
        local_addresses: vec![IpAddr::V4(Ipv4Addr::new(10, 66, 66, 2))],
    }
}

#[test]
fn reads_lockdown_as_enabled_when_the_file_says_so() {
    // When
    let persisted_lockdown = parse_persisted_lockdown(r#"{"enabled":true}"#);

    // Then
    assert_eq!(persisted_lockdown, PersistedLockdown { enabled: true });
}

#[test]
fn reads_lockdown_as_off_when_the_file_is_not_json() {
    // When
    let persisted_lockdown = parse_persisted_lockdown("not json");

    // Then
    assert_eq!(persisted_lockdown, PersistedLockdown { enabled: false });
}

#[test]
fn reads_lockdown_as_off_when_the_file_lacks_the_flag() {
    // When
    let persisted_lockdown = parse_persisted_lockdown("{}");

    // Then
    assert_eq!(persisted_lockdown, PersistedLockdown { enabled: false });
}

#[test]
fn closes_the_firewall_at_startup_when_lockdown_was_left_enabled() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new().with_file("/state/lockdown.json", r#"{"enabled":true}"#);
    let protection = SessionProtection::new(&firewall, &files);

    // When
    protection.restore_lockdown(Path::new("/state/lockdown.json"));

    // Then
    assert!(protection.is_lockdown_enabled());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
}

#[test]
fn leaves_the_firewall_untouched_at_startup_when_lockdown_was_never_enabled() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);

    // When
    protection.restore_lockdown(Path::new("/state/lockdown.json"));

    // Then
    assert!(!protection.is_lockdown_enabled());
    assert_eq!(firewall.current_policy(), None);
}

#[test]
fn keeps_lockdown_enabled_when_the_firewall_rejects_it_at_startup() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new().with_file("/state/lockdown.json", r#"{"enabled":true}"#);
    let protection = SessionProtection::new(&firewall, &files);
    firewall.reject_with("pf is busy");

    // When
    protection.restore_lockdown(Path::new("/state/lockdown.json"));

    // Then
    assert!(protection.is_lockdown_enabled());
    assert_eq!(firewall.current_policy(), None);
}

#[test]
fn persists_lockdown_and_closes_the_firewall_when_enabled_with_no_session()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);

    // When
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, false)?;

    // Then
    assert!(protection.is_lockdown_enabled());
    assert_eq!(
        files.content_of("/state/lockdown.json"),
        Some(r#"{"enabled":true}"#.to_string())
    );
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
    Ok(())
}

#[test]
fn persists_lockdown_and_opens_the_firewall_when_disabled_with_no_session()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, false)?;

    // When
    protection.set_lockdown(Path::new("/state/lockdown.json"), false, false)?;

    // Then
    assert!(!protection.is_lockdown_enabled());
    assert_eq!(
        files.content_of("/state/lockdown.json"),
        Some(r#"{"enabled":false}"#.to_string())
    );
    assert_eq!(firewall.current_policy(), Some(FirewallPolicy::Open));
    Ok(())
}

#[test]
fn keeps_the_tunnel_passage_open_when_lockdown_is_enabled_during_a_live_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.protect_session(build_passage())?;

    // When
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, true)?;

    // Then
    assert!(protection.is_lockdown_enabled());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed {
            passage: Some(build_passage())
        })
    );
    Ok(())
}

#[test]
fn keeps_the_firewall_closed_when_lockdown_is_disabled_while_the_session_is_blocked()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, false)?;
    protection.block_session();

    // When
    protection.set_lockdown(Path::new("/state/lockdown.json"), false, false)?;

    // Then
    assert!(!protection.is_lockdown_enabled());
    assert!(protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
    Ok(())
}

#[test]
fn rejects_the_lockdown_change_when_it_cannot_be_persisted() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new().read_only();
    let protection = SessionProtection::new(&firewall, &files);

    // When
    let message = protection
        .set_lockdown(Path::new("/state/lockdown.json"), true, false)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "failed to write /state/lockdown.json");
    assert!(!protection.is_lockdown_enabled());
    assert_eq!(firewall.current_policy(), None);
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the exit status text differs on Windows, where no firewall command is run"
)]
fn reports_the_failure_when_the_firewall_rejects_a_lockdown_change() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    firewall.reject_with("pf is busy");

    // When
    let message = protection
        .set_lockdown(Path::new("/state/lockdown.json"), true, false)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command firewall exited with exit status: 1: pf is busy"
    );
}

#[test]
fn closes_the_firewall_around_the_tunnel_when_a_session_is_protected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);

    // When
    protection.protect_session(build_passage())?;

    // Then
    assert!(!protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed {
            passage: Some(build_passage())
        })
    );
    Ok(())
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the exit status text differs on Windows, where no firewall command is run"
)]
fn refuses_to_start_the_session_when_the_firewall_cannot_protect_it() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    firewall.reject_with("syntax error");

    // When
    let message = protection
        .protect_session(build_passage())
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command firewall exited with exit status: 1: syntax error"
    );
}

#[test]
fn closes_the_passage_and_blocks_the_session_when_the_tunnel_drops()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.protect_session(build_passage())?;

    // When
    protection.block_session();

    // Then
    assert!(protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
    Ok(())
}

#[test]
fn reports_the_session_as_blocked_when_the_firewall_rejects_the_block() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    firewall.reject_with("pf is busy");

    // When
    protection.block_session();

    // Then
    assert!(protection.is_session_blocked());
}

#[test]
fn stays_blocked_when_the_new_tunnel_is_not_established_yet() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.block_session();

    // When
    protection.protect_session(build_passage())?;

    // Then
    assert!(protection.is_session_blocked());
    Ok(())
}

#[test]
fn unblocks_the_session_when_the_new_tunnel_is_established() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.block_session();
    protection.protect_session(build_passage())?;

    // When
    protection.mark_session_established();

    // Then
    assert!(!protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed {
            passage: Some(build_passage())
        })
    );
    Ok(())
}

#[test]
fn opens_the_firewall_when_a_blocked_session_ends() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.block_session();

    // When
    protection.end_session();

    // Then
    assert!(!protection.is_session_blocked());
    assert_eq!(firewall.current_policy(), Some(FirewallPolicy::Open));
}

#[test]
fn keeps_the_firewall_closed_with_no_passage_when_a_session_ends_under_lockdown()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, false)?;
    protection.protect_session(build_passage())?;

    // When
    protection.end_session();

    // Then
    assert!(!protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
    Ok(())
}

#[test]
fn ends_the_session_when_the_firewall_cannot_be_opened() {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);
    protection.block_session();
    firewall.reject_with("pf is busy");

    // When
    protection.end_session();

    // Then
    assert!(!protection.is_session_blocked());
    assert_eq!(
        firewall.current_policy(),
        Some(FirewallPolicy::Closed { passage: None })
    );
}

#[test]
fn lockdown_file_is_private_when_persisted() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    let files = InMemoryFileSystem::new();
    let protection = SessionProtection::new(&firewall, &files);

    // When
    protection.set_lockdown(Path::new("/state/lockdown.json"), true, false)?;

    // Then
    assert!(files.is_private("/state/lockdown.json"));
    Ok(())
}
