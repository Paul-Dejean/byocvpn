use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    daemon_client::{DaemonCommand, VpnConnectParams},
    tunnel::TunnelState,
};
use pretty_assertions::assert_eq;

use crate::support::{
    daemon::RunningDaemon, linux_network::delete_interface_with_address,
    network::can_reach_the_internet, wireguard_peer::WireguardPeer,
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
async fn is_blocked_when_the_tunnel_interface_disappears() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    delete_interface_with_address("10.66.66.2")?;

    // Then
    assert_eq!(
        daemon
            .read_state_once_it_leaves(TunnelState::Connected)
            .await?,
        TunnelState::Blocked
    );
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_the_tunnel_interface_disappears()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    delete_interface_with_address("10.66.66.2")?;

    // Then
    daemon
        .read_state_once_it_leaves(TunnelState::Connected)
        .await?;
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn is_connected_when_connect_is_sent_again_after_the_tunnel_dropped()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;
    delete_interface_with_address("10.66.66.2")?;
    daemon
        .read_state_once_it_leaves(TunnelState::Connected)
        .await?;

    // When
    daemon.send(build_connect_command(&peer)?).await?;

    // Then
    assert_eq!(daemon.read_state().await?, TunnelState::Connected);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn lets_other_programs_reach_the_internet_again_when_a_dropped_tunnel_is_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;
    delete_interface_with_address("10.66.66.2")?;
    daemon
        .read_state_once_it_leaves(TunnelState::Connected)
        .await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(can_reach_the_internet().await);
    Ok(())
}
