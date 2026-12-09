use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    daemon::client::{DaemonCommand, VpnConnectParams},
    tunnel::{TunnelState, VpnStatus},
};
use pretty_assertions::{assert_eq, assert_ne};
use serde_json::from_value;

use crate::support::{
    connect_command::{build_connect_command, build_connect_params},
    daemon::RunningDaemon,
    machine::{
        is_routed_through_the_tunnel, read_dns_configuration, read_kill_switch_rules, read_routes,
    },
    network::{can_reach_the_internet, can_resolve},
    wireguard_peer::WireguardPeer,
};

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

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn lets_other_programs_reach_the_internet_again_when_a_blocked_session_is_disconnected()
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
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn removes_every_kill_switch_rule_when_disconnected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert_eq!(read_kill_switch_rules()?, Vec::<String>::new());
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn keeps_the_kill_switch_rules_when_disconnected_under_lockdown()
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
    assert_ne!(read_kill_switch_rules()?, Vec::<String>::new());
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn routes_nothing_through_the_tunnel_when_disconnected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert!(!is_routed_through_the_tunnel("192.0.2.55")?);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn restores_the_routes_it_found_when_disconnected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let routes_before_connecting = read_routes()?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert_eq!(read_routes()?, routes_before_connecting);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn restores_the_dns_configuration_it_found_when_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    let peer = WireguardPeer::start().await?;
    let dns_before_connecting = read_dns_configuration()?;
    daemon.send(build_connect_command(&peer)?).await?;

    // When
    daemon.send(DaemonCommand::Disconnect).await?;

    // Then
    assert_eq!(read_dns_configuration()?, dns_before_connecting);
    Ok(())
}
