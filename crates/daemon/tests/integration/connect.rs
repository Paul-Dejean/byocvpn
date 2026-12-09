use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    daemon::client::{DaemonCommand, VpnConnectParams},
    tunnel::{TunnelMetrics, TunnelState, VpnStatus},
};
use pretty_assertions::{assert_eq, assert_ne};
use serde_json::{from_value, json};

#[cfg(target_os = "macos")]
use crate::support::macos_network::{add_network_service, read_dns_servers_once_they_are_set};
use crate::support::{
    connect_command::{build_connect_command, build_connect_params},
    daemon::RunningDaemon,
    machine::{is_routed_through_the_tunnel, read_dns_configuration, read_kill_switch_rules},
    network::{can_reach_the_internet, send_datagram, start_resolving},
    wireguard_peer::WireguardPeer,
};

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn is_connected_when_connect_succeeds() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    let status: VpnStatus = from_value(daemon.send(DaemonCommand::Status).await?)?;
    assert_eq!(status.state, TunnelState::Connected);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn reports_the_instance_it_is_connected_to_when_connected() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    let status = daemon.send(DaemonCommand::Status).await?;

    // Then
    assert_eq!(
        status.get("instance"),
        Some(&json!({
            "instanceId": "i-0123456789abcdef0",
            "publicIpV4": "203.0.113.10",
            "publicIpV6": null,
            "region": "eu-west-3",
            "provider": "AWS"
        }))
    );
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn completes_a_wireguard_handshake_with_the_server_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    send_datagram("192.0.2.55:4000").await?;

    // Then
    assert!(peer.establishes_a_session().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn sends_the_traffic_of_other_programs_through_the_tunnel_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    send_datagram("192.0.2.55:4000").await?;

    // Then
    assert!(peer.receives_a_packet_for("192.0.2.55:4000").await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn sends_name_lookups_to_the_dns_server_of_the_vpn_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    start_resolving("byocvpn-integration.example.com");

    // Then
    assert!(peer.receives_a_packet_for("10.66.66.1:53").await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn counts_the_packets_received_from_the_server_when_a_session_is_established()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;
    send_datagram("192.0.2.55:4000").await?;
    peer.establishes_a_session().await;

    // When
    let metrics: TunnelMetrics = from_value(daemon.send(DaemonCommand::Stats).await?)?;

    // Then
    assert!(metrics.packets_received > 0, "{metrics:?}");
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn rejects_a_second_connect_when_a_tunnel_is_already_running()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    let message = daemon
        .send(build_connect_command(&peer)?)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "tunnel already running");
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_the_server_forwards_nothing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn rejects_the_connect_when_the_private_key_is_too_short() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let connect_with_a_short_key = DaemonCommand::Connect(Box::new(VpnConnectParams {
        private_key: vec![0x11; 31],
        ..build_connect_params(&peer)?
    }));

    // When
    let message = daemon
        .send(connect_with_a_short_key)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for private_key: key must be exactly 32 bytes"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn is_blocked_when_connect_fails_after_the_firewall_closed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let connect_with_a_short_key = DaemonCommand::Connect(Box::new(VpnConnectParams {
        private_key: vec![0x11; 31],
        ..build_connect_params(&peer)?
    }));

    // When
    drop(daemon.send(connect_with_a_short_key).await);

    // Then
    assert_eq!(daemon.read_state().await?, TunnelState::Blocked);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_connect_fails_after_the_firewall_closed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let connect_with_a_short_key = DaemonCommand::Connect(Box::new(VpnConnectParams {
        private_key: vec![0x11; 31],
        ..build_connect_params(&peer)?
    }));

    // When
    drop(daemon.send(connect_with_a_short_key).await);

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn is_connected_when_connect_is_sent_again_after_a_failed_connect()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let connect_with_a_short_key = DaemonCommand::Connect(Box::new(VpnConnectParams {
        private_key: vec![0x11; 31],
        ..build_connect_params(&peer)?
    }));
    drop(daemon.send(connect_with_a_short_key).await);

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert_eq!(daemon.read_state().await?, TunnelState::Connected);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn installs_kill_switch_rules_when_connected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert_ne!(read_kill_switch_rules()?, Vec::<String>::new());
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn routes_the_lower_half_of_the_ipv4_addresses_through_the_tunnel_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert!(is_routed_through_the_tunnel("192.0.2.55")?);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn routes_the_upper_half_of_the_ipv4_addresses_through_the_tunnel_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert!(is_routed_through_the_tunnel("198.51.100.7")?);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn routes_ipv6_addresses_through_the_tunnel_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert!(is_routed_through_the_tunnel("2001:db8::1")?);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn changes_the_dns_configuration_when_connected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let dns_before_connecting = read_dns_configuration()?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert_ne!(read_dns_configuration()?, dns_before_connecting);
    Ok(())
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn sets_the_vpn_dns_on_a_network_service_when_it_appears_while_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    let added_service = add_network_service()?;

    // Then
    assert_eq!(
        read_dns_servers_once_they_are_set(&added_service).await?,
        ["10.66.66.1"]
    );
    Ok(())
}
