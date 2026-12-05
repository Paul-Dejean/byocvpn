use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn metrics_are_absent_when_there_is_no_tunnel() {
    // When
    let metrics = get_current_metrics().await;

    // Then
    assert_eq!(metrics, None);
}
