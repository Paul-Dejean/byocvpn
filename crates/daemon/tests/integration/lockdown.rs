use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::daemon::client::DaemonCommand;
use pretty_assertions::{assert_eq, assert_ne};
use serde_json::json;

use crate::support::{
    daemon::RunningDaemon,
    machine::read_kill_switch_rules,
    network::{can_reach_the_internet, request_relay_tunnel},
};

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn is_disabled_when_the_daemon_has_just_started() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    let lockdown = daemon.send(DaemonCommand::GetLockdown).await?;

    // Then
    assert_eq!(lockdown, json!(false));
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn is_reported_as_enabled_when_it_was_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // When
    let lockdown = daemon.send(DaemonCommand::GetLockdown).await?;

    // Then
    assert_eq!(lockdown, json!(true));
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn blocks_other_programs_from_the_internet_when_enabled() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn lets_other_programs_reach_the_internet_again_when_disabled()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // When
    daemon
        .send(DaemonCommand::SetLockdown { enabled: false })
        .await?;

    // Then
    assert!(can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn keeps_the_cloud_relay_working_when_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // When
    let status_line = request_relay_tunnel("sts.amazonaws.com:443").await?;

    // Then
    assert_eq!(status_line, "HTTP/1.1 200");
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn closes_the_firewall_again_when_the_daemon_restarts_with_lockdown_left_enabled()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let mut daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // When
    daemon.restart_with_the_firewall_opened_by_hand().await?;

    // Then
    assert!(!can_reach_the_internet().await);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn is_still_reported_as_enabled_when_the_daemon_restarts() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let mut daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;
    daemon.restart_with_the_firewall_opened_by_hand().await?;

    // When
    let lockdown = daemon.send(DaemonCommand::GetLockdown).await?;

    // Then
    assert_eq!(lockdown, json!(true));
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn installs_kill_switch_rules_when_lockdown_is_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // Then
    assert_ne!(read_kill_switch_rules()?, Vec::<String>::new());
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn removes_every_kill_switch_rule_when_lockdown_is_disabled()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;
    daemon
        .send(DaemonCommand::SetLockdown { enabled: true })
        .await?;

    // When
    daemon
        .send(DaemonCommand::SetLockdown { enabled: false })
        .await?;

    // Then
    assert_eq!(read_kill_switch_rules()?, Vec::<String>::new());
    Ok(())
}
