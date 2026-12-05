use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    daemon_client::{DaemonCommand, VpnConnectParams},
    tunnel::{TunnelMetrics, TunnelState, VpnStatus},
};
use pretty_assertions::assert_eq;
use serde_json::{from_value, json};

use crate::support::{
    daemon::RunningDaemon,
    network::{can_reach_the_internet, can_resolve, send_datagram},
    wireguard_peer::WireguardPeer,
};

fn build_connect_command(peer: &WireguardPeer) -> StdResult<DaemonCommand, Box<dyn StdError>> {
    Ok(DaemonCommand::Connect(Box::new(VpnConnectParams {
        instance_id: "i-0123456789abcdef0".to_string(),
        private_key: WireguardPeer::client_private_key(),
        public_key: WireguardPeer::public_key(),
        server_endpoint: peer.endpoint(),
        private_ipv4: "10.66.66.2/24".parse()?,
        private_ipv6: "fd42:42:42::2/64".parse()?,
        dns_servers: vec!["10.66.66.1".to_string()],
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
    })))
}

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
    can_resolve("byocvpn-integration.example.com").await;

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
async fn is_disconnected_when_disconnect_succeeds() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    let status: VpnStatus = from_value(daemon.send(DaemonCommand::Status).await?)?;
    assert_eq!(status.state, TunnelState::Disconnected);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn lets_other_programs_reach_the_internet_directly_again_when_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn resolves_names_with_the_dns_of_the_machine_again_when_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(can_resolve("github.com").await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_disconnected_under_lockdown()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}
