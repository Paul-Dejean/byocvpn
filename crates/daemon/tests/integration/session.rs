use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{daemon::client::DaemonCommand, tunnel::TunnelState};
use pretty_assertions::assert_eq;

use crate::support::{
    connect_command::build_connect_command,
    daemon::RunningDaemon,
    machine::read_dns_configuration,
    network::{can_reach_the_internet, can_resolve},
    wireguard_peer::WireguardPeer,
};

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

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn restores_the_dns_configuration_it_found_when_restore_dns_is_run_after_a_crash()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let dns_before_connecting = read_dns_configuration()?;
    daemon.send(build_connect_command(&peer)?).await?;
    daemon.crash();

    // When
    daemon.restore_dns_as_the_uninstaller_does()?;

    // Then
    assert_eq!(read_dns_configuration()?, dns_before_connecting);
    Ok(())
}
