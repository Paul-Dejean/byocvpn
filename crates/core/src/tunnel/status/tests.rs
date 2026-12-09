use pretty_assertions::assert_eq;

use super::*;

#[test]
fn has_a_session_when_connected() {
    // Given
    let status = VpnStatus {
        state: TunnelState::Connected,
        ..VpnStatus::disconnected()
    };

    // When
    let has_session = status.has_session();

    // Then
    assert_eq!(has_session, true);
}

#[test]
fn has_a_session_when_blocked() {
    // Given
    let status = VpnStatus {
        state: TunnelState::Blocked,
        ..VpnStatus::disconnected()
    };

    // When
    let has_session = status.has_session();

    // Then
    assert_eq!(has_session, true);
}

#[test]
fn has_no_session_when_disconnected() {
    // Given
    let status = VpnStatus::disconnected();

    // When
    let has_session = status.has_session();

    // Then
    assert_eq!(has_session, false);
}
