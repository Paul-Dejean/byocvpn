use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn sends_disconnect_when_the_daemon_is_running() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = TestDaemonClient::new().connected_to(build_connected_instance());

    // When
    disconnect(&daemon).await?;

    // Then
    assert_eq!(daemon.commands_received(), [DaemonCommand::Disconnect]);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_daemon_is_not_running() {
    // Given
    let daemon = TestDaemonClient::new().stopped();

    // When
    let message = disconnect(&daemon)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "daemon is not running");
}
