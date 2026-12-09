use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{daemon::client::DaemonCommand, tunnel::TunnelState};
use pretty_assertions::assert_eq;

use crate::support::{
    connect_command::build_connect_command,
    daemon::RunningDaemon,
    linux_network::{
        can_reach_the_internet_through, delete_interface_with_address, find_physical_interface,
    },
    network::can_reach_the_internet,
    wireguard_peer::WireguardPeer,
};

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
