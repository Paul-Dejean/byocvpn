use std::{error::Error as StdError, result::Result as StdResult, time::Duration};

use pretty_assertions::assert_eq;

use super::*;

#[test]
fn is_connected_when_the_tunnel_is_running() {
    // When
    let state = decide_tunnel_state(Some(true), false, true);

    // Then
    assert_eq!(state, TunnelState::Connected);
}

#[test]
fn is_blocked_when_the_tunnel_stopped_by_itself() {
    // When
    let state = decide_tunnel_state(Some(false), false, true);

    // Then
    assert_eq!(state, TunnelState::Blocked);
}

#[test]
fn is_blocked_when_the_session_never_got_its_tunnel() {
    // When
    let state = decide_tunnel_state(None, true, true);

    // Then
    assert_eq!(state, TunnelState::Blocked);
}

#[test]
fn is_disconnected_when_there_is_no_tunnel_and_no_blocked_session() {
    // When
    let state = decide_tunnel_state(None, false, true);

    // Then
    assert_eq!(state, TunnelState::Disconnected);
}

#[test]
fn is_disconnected_when_the_tunnel_dropped_without_an_enforced_firewall() {
    // When
    let state = decide_tunnel_state(Some(false), true, false);

    // Then
    assert_eq!(state, TunnelState::Disconnected);
}

#[test]
fn is_disconnected_when_the_session_is_blocked_without_an_enforced_firewall() {
    // When
    let state = decide_tunnel_state(None, true, false);

    // Then
    assert_eq!(state, TunnelState::Disconnected);
}

#[test]
fn reports_whole_unix_seconds_when_the_connection_time_has_milliseconds() {
    // Given
    let connected_at = SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_750);

    // When
    let unix_seconds = to_unix_seconds(connected_at);

    // Then
    assert_eq!(unix_seconds, Some(1_700_000_000));
}

#[test]
fn reports_no_time_when_the_connection_time_precedes_the_epoch() {
    // Given
    let connected_at = SystemTime::UNIX_EPOCH - Duration::from_secs(1);

    // When
    let unix_seconds = to_unix_seconds(connected_at);

    // Then
    assert_eq!(unix_seconds, None);
}

#[tokio::test]
async fn is_disconnected_with_no_details_when_there_is_no_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // When
    let status = get_vpn_status().await?;

    // Then
    assert_eq!(status.state, TunnelState::Disconnected);
    assert_eq!(status.instance, None);
    assert_eq!(status.metrics, None);
    assert_eq!(status.connected_at, None);
    assert_eq!(status.connection_error, None);
    Ok(())
}
