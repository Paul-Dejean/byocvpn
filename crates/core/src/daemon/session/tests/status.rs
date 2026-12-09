use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn is_disconnected_when_the_daemon_is_not_running() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let daemon = TestDaemonClient::new()
        .connected_to(build_connected_instance())
        .stopped();

    // When
    let status = fetch_vpn_status(&daemon).await?;

    // Then
    assert_eq!(status, VpnStatus::disconnected());
    Ok(())
}
