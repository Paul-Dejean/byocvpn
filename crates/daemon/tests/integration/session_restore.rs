use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    daemon_client::{DaemonCommand, VpnConnectParams},
    tunnel::TunnelState,
};
use pretty_assertions::assert_eq;

use crate::support::{
    daemon::RunningDaemon,
    network::{can_reach_the_internet, can_resolve},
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
async fn is_connected_again_when_the_daemon_restarts_after_a_crash_with_a_saved_session()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;
    daemon.save_wireguard_config(
        "aws-eu-west-3-i-0123456789abcdef0.conf",
        &peer.build_client_config(),
    )?;

    // When
    daemon.restart_after_a_crash().await?;

    // Then
    assert_eq!(daemon.read_state().await?, TunnelState::Connected);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn is_blocked_when_the_daemon_restarts_and_the_config_of_the_saved_session_is_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.restart_with_the_firewall_opened_by_hand().await?;

    // Then
    assert_eq!(daemon.read_state().await?, TunnelState::Blocked);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_the_saved_session_cannot_be_restored()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.restart_with_the_firewall_opened_by_hand().await?;

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_other_programs_off_the_internet_when_the_daemon_is_killed_while_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.crash();

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn resolves_names_with_the_dns_of_the_machine_again_when_disconnected_after_a_crash()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;
    daemon.save_wireguard_config(
        "aws-eu-west-3-i-0123456789abcdef0.conf",
        &peer.build_client_config(),
    )?;
    daemon.restart_after_a_crash().await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(can_resolve("github.com").await);
    Ok(())
}
