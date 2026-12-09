use pretty_assertions::assert_eq;

use super::*;

#[test]
fn is_connectable_when_running() {
    // When
    let is_connectable = InstanceState::Running.is_connectable();

    // Then
    assert_eq!(is_connectable, true);
}

#[test]
fn is_not_connectable_when_wireguard_is_still_installing() {
    // When
    let is_connectable = InstanceState::Installing.is_connectable();

    // Then
    assert_eq!(is_connectable, false);
}

#[test]
fn is_not_connectable_when_stopped() {
    // When
    let is_connectable = InstanceState::Stopped.is_connectable();

    // Then
    assert_eq!(is_connectable, false);
}

#[test]
fn is_not_connectable_when_terminating() {
    // When
    let is_connectable = InstanceState::Terminating.is_connectable();

    // Then
    assert_eq!(is_connectable, false);
}
