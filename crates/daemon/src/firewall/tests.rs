use std::{error::Error as StdError, net::Ipv4Addr, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::InMemoryFirewall;

fn build_passage() -> TunnelPassage {
    TunnelPassage {
        server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        interface_name: "utun7".to_string(),
        local_addresses: vec![IpAddr::V4(Ipv4Addr::new(10, 66, 66, 2))],
    }
}

#[test]
fn closes_around_the_tunnel_when_connected() {
    // When
    let policy = decide_firewall_policy(TunnelState::Connected, false, Some(build_passage()));

    // Then
    assert_eq!(
        policy,
        FirewallPolicy::Closed {
            passage: Some(build_passage())
        }
    );
}

#[test]
fn keeps_the_tunnel_passage_when_connected_under_lockdown() {
    // When
    let policy = decide_firewall_policy(TunnelState::Connected, true, Some(build_passage()));

    // Then
    assert_eq!(
        policy,
        FirewallPolicy::Closed {
            passage: Some(build_passage())
        }
    );
}

#[test]
fn closes_with_no_passage_when_blocked_even_if_a_tunnel_is_named() {
    // When
    let policy = decide_firewall_policy(TunnelState::Blocked, false, Some(build_passage()));

    // Then
    assert_eq!(policy, FirewallPolicy::Closed { passage: None });
}

#[test]
fn stays_open_when_disconnected_without_lockdown() {
    // When
    let policy = decide_firewall_policy(TunnelState::Disconnected, false, None);

    // Then
    assert_eq!(policy, FirewallPolicy::Open);
}

#[test]
fn closes_with_no_passage_when_disconnected_under_lockdown() {
    // When
    let policy = decide_firewall_policy(TunnelState::Disconnected, true, None);

    // Then
    assert_eq!(policy, FirewallPolicy::Closed { passage: None });
}

#[test]
fn opens_the_firewall_when_the_policy_is_open() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();
    enforce_firewall_policy(&firewall, &FirewallPolicy::Closed { passage: None })?;

    // When
    enforce_firewall_policy(&firewall, &FirewallPolicy::Open)?;

    // Then
    assert_eq!(firewall.current_policy(), Some(FirewallPolicy::Open));
    Ok(())
}

#[test]
fn closes_the_firewall_around_the_passage_when_the_policy_is_closed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let firewall = InMemoryFirewall::new();

    // When
    enforce_firewall_policy(
        &firewall,
        &FirewallPolicy::Closed {
            passage: Some(build_passage()),
        },
    )?;

    // Then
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
fn returns_the_failure_when_the_firewall_rejects_the_policy() {
    // Given
    let firewall = InMemoryFirewall::new();
    firewall.reject_with("permission denied");

    // When
    let message = enforce_firewall_policy(&firewall, &FirewallPolicy::Closed { passage: None })
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command firewall exited with exit status: 1: permission denied"
    );
    assert_eq!(firewall.current_policy(), None);
}
