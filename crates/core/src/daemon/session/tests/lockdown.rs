use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn sends_the_requested_state_when_lockdown_is_set() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = TestDaemonClient::new();

    // When
    set_lockdown(&daemon, true).await?;

    // Then
    assert_eq!(
        daemon.commands_received(),
        [DaemonCommand::SetLockdown { enabled: true }]
    );
    Ok(())
}

#[tokio::test]
async fn is_reported_as_enabled_when_the_daemon_has_it_enabled() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = TestDaemonClient::new().with_lockdown_enabled();

    // When
    let is_enabled = fetch_lockdown(&daemon).await?;

    // Then
    assert_eq!(is_enabled, true);
    Ok(())
}

#[tokio::test]
async fn is_reported_as_disabled_when_the_daemon_is_not_running() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let daemon = TestDaemonClient::new().with_lockdown_enabled().stopped();

    // When
    let is_enabled = fetch_lockdown(&daemon).await?;

    // Then
    assert_eq!(is_enabled, false);
    Ok(())
}
