use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    daemon_client::{DaemonCommand, VpnConnectParams},
};

use crate::support::{
    daemon::RunningDaemon,
    linux_network::{can_reach_the_internet_through, find_physical_interface},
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
async fn reaches_the_internet_through_the_physical_interface_when_not_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let _daemon = RunningDaemon::start().await?;
    let physical_interface = find_physical_interface()?;

    // When
    let is_reachable = can_reach_the_internet_through(&physical_interface).await?;

    // Then
    assert!(is_reachable);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn blocks_a_program_bound_to_the_physical_interface_when_connected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let physical_interface = find_physical_interface()?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    let is_reachable = can_reach_the_internet_through(&physical_interface).await?;

    // Then
    assert!(!is_reachable);
    Ok(())
}
