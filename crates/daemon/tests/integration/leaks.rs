use std::{error::Error as StdError, result::Result as StdResult};

use crate::support::{
    connect_command::build_connect_command,
    daemon::RunningDaemon,
    linux_network::{can_reach_the_internet_through, find_physical_interface},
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
