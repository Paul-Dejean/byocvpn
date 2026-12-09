use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::daemon::client::DaemonCommand;
use pretty_assertions::assert_eq;
use serde_json::json;

use crate::support::{
    daemon::RunningDaemon, machine::read_kill_switch_rules, network::can_reach_the_internet,
};

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn answers_the_health_check_when_the_daemon_is_listening() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    let response = daemon.send(DaemonCommand::HealthCheck).await?;

    // Then
    assert_eq!(response, json!(null));
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn is_disconnected_with_no_details_when_the_daemon_has_just_started()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    let status = daemon.send(DaemonCommand::Status).await?;

    // Then
    assert_eq!(
        status,
        json!({
            "state": "disconnected",
            "instance": null,
            "metrics": null,
            "connectedAt": null
        })
    );
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn reports_no_stats_when_there_is_no_tunnel() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = RunningDaemon::start().await?;

    // When
    let stats = daemon.send(DaemonCommand::Stats).await?;

    // Then
    assert_eq!(stats, json!(null));
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall"]
async fn leaves_the_internet_reachable_when_the_daemon_has_just_started()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let _daemon = RunningDaemon::start().await?;

    // When
    let is_reachable = can_reach_the_internet().await;

    // Then
    assert!(is_reachable);
    Ok(())
}

#[tokio::test]
#[ignore = "starts the real daemon as root and changes the machine's firewall, routes and DNS"]
async fn no_kill_switch_rule_is_installed_when_the_daemon_has_just_started()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let _daemon = RunningDaemon::start().await?;

    // When
    let rules = read_kill_switch_rules()?;

    // Then
    assert_eq!(rules, Vec::<String>::new());
    Ok(())
}
