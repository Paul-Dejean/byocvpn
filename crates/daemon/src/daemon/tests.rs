use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::tunnel::TunnelState;
use pretty_assertions::assert_eq;
use serde_json::json;

use super::*;

#[test]
fn names_the_span_status_when_the_command_is_status() {
    // When
    let kind = describe_command(&DaemonCommand::Status);

    // Then
    assert_eq!(kind, "status");
}

#[test]
fn names_the_span_health_check_when_the_command_is_a_health_check() {
    // When
    let kind = describe_command(&DaemonCommand::HealthCheck);

    // Then
    assert_eq!(kind, "health_check");
}

#[test]
fn names_the_span_set_lockdown_when_the_command_changes_lockdown() {
    // When
    let kind = describe_command(&DaemonCommand::SetLockdown { enabled: true });

    // Then
    assert_eq!(kind, "set_lockdown");
}

#[tokio::test]
async fn answers_ok_with_no_payload_when_health_checked() -> StdResult<(), Box<dyn StdError>> {
    // When
    let response = respond_to_line(r#"{"type":"health_check"}"#).await;

    // Then
    assert_eq!(
        serde_json::to_value(&response)?,
        json!({"status": "ok", "payload": null})
    );
    Ok(())
}

#[tokio::test]
async fn reports_disconnected_with_no_details_when_status_is_requested_without_a_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // When
    let response = respond_to_line(r#"{"type":"status"}"#).await;

    // Then
    let DaemonResponse::Ok(payload) = response else {
        return Err(format!("expected an ok response, got {response:?}").into());
    };
    assert_eq!(
        payload,
        json!({
            "state": serde_json::to_value(TunnelState::Disconnected)?,
            "instance": null,
            "metrics": null,
            "connectedAt": null
        })
    );
    Ok(())
}

#[tokio::test]
async fn reports_lockdown_off_when_lockdown_was_never_enabled() -> StdResult<(), Box<dyn StdError>>
{
    // When
    let response = respond_to_line(r#"{"type":"get_lockdown"}"#).await;

    // Then
    let DaemonResponse::Ok(payload) = response else {
        return Err(format!("expected an ok response, got {response:?}").into());
    };
    assert_eq!(payload, Value::Bool(false));
    Ok(())
}

#[tokio::test]
async fn reports_no_metrics_when_stats_are_requested_without_a_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // When
    let response = respond_to_line(r#"{"type":"stats"}"#).await;

    // Then
    let DaemonResponse::Ok(payload) = response else {
        return Err(format!("expected an ok response, got {response:?}").into());
    };
    assert_eq!(payload, Value::Null);
    Ok(())
}

#[tokio::test]
async fn answers_an_error_when_the_line_is_not_json() {
    // When
    let response = respond_to_line("not json at all").await;

    // Then
    assert!(matches!(response, DaemonResponse::Err(_)), "{response:?}");
}

#[tokio::test]
async fn answers_an_error_when_the_command_is_unknown() {
    // When
    let response = respond_to_line(r#"{"type":"reboot"}"#).await;

    // Then
    assert!(matches!(response, DaemonResponse::Err(_)), "{response:?}");
}
