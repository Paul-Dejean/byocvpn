use std::process::id as process_id;

#[cfg(unix)]
use byocvpn_core::error::DaemonError;
use byocvpn_core::{
    daemon_client::{DaemonCommand, DaemonResponse},
    error::{Error, Result},
    ipc::{IpcSocket, socket_path},
    logging::{LoggingFormat, initialize_logging},
};
use serde_json::Value;
#[cfg(unix)]
use tokio::fs::create_dir_all;
#[cfg(unix)]
use tracing::debug;
use tracing::{Instrument, debug_span, error, info, warn};

use crate::{
    relay::run_cloud_relay,
    vpn::{
        connect::connect_vpn,
        disconnect::disconnect_vpn,
        metrics::get_current_metrics,
        protection::{is_lockdown_enabled, restore_lockdown, set_lockdown},
        restore::try_restore_session,
        status::get_vpn_status,
    },
};

pub async fn run_daemon() -> Result<()> {
    initialize_logging("info", LoggingFormat::DETAILED);
    let socket_path = socket_path();

    #[cfg(unix)]
    if let Some(socket_dir) = socket_path.parent() {
        debug!("creating socket directory: {}", socket_dir.display());
        create_dir_all(socket_dir)
            .await
            .map_err(DaemonError::Socket)?;
    }

    restore_lockdown();
    let mut listener = IpcSocket::bind(socket_path.clone()).await?;
    drop(tokio::spawn(run_cloud_relay()));

    try_restore_session().await;

    info!(socket = %socket_path.to_string_lossy(), pid = process_id(), "daemon listening");

    loop {
        let mut stream = listener.accept().await?;

        while let Ok(Some(line)) = stream.read_message().await {
            let response = respond_to_line(&line).await;

            match serde_json::to_string(&response) {
                Ok(json) => {
                    if stream.send_message(&json).await.is_err() {
                        warn!("failed to send response to client");
                    }
                }
                Err(error) => {
                    error!(%error, "failed to serialize response");
                }
            }
        }
    }
}

pub async fn respond_to_line(line: &str) -> DaemonResponse {
    match serde_json::from_str::<DaemonCommand>(line) {
        Ok(command) => {
            let span = debug_span!("command", kind = describe_command(&command));
            match handle_command(command).instrument(span).await {
                Ok(value) => DaemonResponse::Ok(value),
                Err(error) => {
                    warn!(error = %error.describe(), "command failed");
                    DaemonResponse::Err(error.to_payload())
                }
            }
        }
        Err(error) => {
            warn!(%error, "invalid command");
            DaemonResponse::Err(Error::from(error).to_payload())
        }
    }
}

const fn describe_command(command: &DaemonCommand) -> &'static str {
    match command {
        DaemonCommand::Connect(_) => "connect",
        DaemonCommand::Disconnect => "disconnect",
        DaemonCommand::Status => "status",
        DaemonCommand::Stats => "stats",
        DaemonCommand::HealthCheck => "health_check",
        DaemonCommand::SetLockdown { .. } => "set_lockdown",
        DaemonCommand::GetLockdown => "get_lockdown",
    }
}

async fn handle_command(command: DaemonCommand) -> Result<Value> {
    match command {
        DaemonCommand::Connect(params) => {
            connect_vpn(*params).await?;
            Ok(Value::Null)
        }
        DaemonCommand::Disconnect => {
            disconnect_vpn().await?;
            Ok(Value::Null)
        }
        DaemonCommand::Status => Ok(serde_json::to_value(get_vpn_status().await?)?),
        DaemonCommand::Stats => Ok(serde_json::to_value(get_current_metrics().await)?),
        DaemonCommand::HealthCheck => Ok(Value::Null),
        DaemonCommand::SetLockdown { enabled } => {
            set_lockdown(enabled)?;
            Ok(Value::Null)
        }
        DaemonCommand::GetLockdown => Ok(Value::Bool(is_lockdown_enabled())),
    }
}

#[cfg(test)]
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult};

    use byocvpn_core::tunnel::{TunnelState, VpnStatus};

    use super::*;

    #[tokio::test]
    async fn a_health_check_answers_ok_with_no_payload() -> StdResult<(), Box<dyn StdError>> {
        let response = respond_to_line(r#"{"type":"health_check"}"#).await;

        let DaemonResponse::Ok(payload) = response else {
            return Err(format!("expected an ok response, got {response:?}").into());
        };
        assert_eq!(payload, Value::Null);
        Ok(())
    }

    #[tokio::test]
    async fn status_without_a_tunnel_reports_disconnected() -> StdResult<(), Box<dyn StdError>> {
        let response = respond_to_line(r#"{"type":"status"}"#).await;

        let DaemonResponse::Ok(payload) = response else {
            return Err(format!("expected an ok response, got {response:?}").into());
        };
        let status: VpnStatus = serde_json::from_value(payload)?;
        assert_eq!(status.state, TunnelState::Disconnected);
        assert_eq!(status.instance, None);
        assert_eq!(status.connected_at, None);
        Ok(())
    }

    #[tokio::test]
    async fn get_lockdown_reports_the_flag_held_in_memory() -> StdResult<(), Box<dyn StdError>> {
        let response = respond_to_line(r#"{"type":"get_lockdown"}"#).await;

        let DaemonResponse::Ok(payload) = response else {
            return Err(format!("expected an ok response, got {response:?}").into());
        };
        assert_eq!(payload, Value::Bool(false));
        Ok(())
    }

    #[tokio::test]
    async fn an_unparsable_line_answers_an_error_instead_of_closing_the_stream()
    -> StdResult<(), Box<dyn StdError>> {
        let response = respond_to_line("not json at all").await;

        let DaemonResponse::Err(payload) = response else {
            return Err(format!("expected an error response, got {response:?}").into());
        };
        assert_ne!(payload.message, "");
        Ok(())
    }

    #[tokio::test]
    async fn an_unknown_command_answers_an_error() {
        let response = respond_to_line(r#"{"type":"reboot"}"#).await;

        assert!(matches!(response, DaemonResponse::Err(_)), "{response:?}");
    }

    #[test]
    fn command_kinds_name_the_span() {
        assert_eq!(describe_command(&DaemonCommand::Status), "status");
        assert_eq!(
            describe_command(&DaemonCommand::HealthCheck),
            "health_check"
        );
    }
}
