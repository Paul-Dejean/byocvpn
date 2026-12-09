use std::{
    env::temp_dir, error::Error as StdError, future::pending, path::PathBuf,
    process::id as process_id, result::Result as StdResult,
};

use pretty_assertions::assert_eq;
use serde_json::json;
use tokio::spawn;

use super::*;
use crate::daemon::ipc::IpcSocket;

fn build_socket_path(name: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(format!(r"\\.\pipe\byocvpn-test-{}-{name}", process_id()))
    } else {
        temp_dir().join(format!("byocvpn-test-{}-{name}.sock", process_id()))
    }
}

#[tokio::test]
async fn returns_the_payload_when_the_daemon_answers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let socket_path = build_socket_path("answers");
    let mut listener = IpcSocket::bind(socket_path.clone()).await?;
    drop(spawn(async move {
        if let Ok(mut stream) = listener.accept().await
            && let Ok(Some(_command)) = stream.read_message().await
        {
            let _sent = stream
                .send_message(r#"{"status":"ok","payload":"healthy"}"#)
                .await;
        }
    }));

    // When
    let response = request_daemon(
        &socket_path,
        &DaemonCommand::HealthCheck,
        Duration::from_secs(5),
    )
    .await?;

    // Then
    assert_eq!(response, json!("healthy"));
    Ok(())
}

#[tokio::test]
async fn gives_up_when_the_daemon_does_not_answer_in_time() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let socket_path = build_socket_path("silent");
    let mut listener = IpcSocket::bind(socket_path.clone()).await?;
    drop(spawn(async move {
        let _stream = listener.accept().await;
        pending::<()>().await;
    }));

    // When
    let message = request_daemon(
        &socket_path,
        &DaemonCommand::Status,
        Duration::from_millis(200),
    )
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "daemon did not answer in time");
    Ok(())
}

#[tokio::test]
async fn is_not_answering_when_the_daemon_ignores_the_health_check()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let socket_path = build_socket_path("ignores-health-check");
    let mut listener = IpcSocket::bind(socket_path.clone()).await?;
    drop(spawn(async move {
        let _stream = listener.accept().await;
        pending::<()>().await;
    }));

    // When
    let is_answering = is_daemon_answering(&socket_path, Duration::from_millis(200)).await;

    // Then
    assert_eq!(is_answering, false);
    Ok(())
}

#[tokio::test]
async fn is_not_answering_when_nothing_listens() {
    // Given
    let socket_path = build_socket_path("nothing-listens");

    // When
    let is_answering = is_daemon_answering(&socket_path, Duration::from_millis(200)).await;

    // Then
    assert_eq!(is_answering, false);
}
