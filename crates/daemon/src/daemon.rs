use std::process::id as process_id;

#[cfg(unix)]
use byocvpn_core::error::DaemonError;
use byocvpn_core::{
    daemon::{
        client::{DaemonCommand, DaemonResponse},
        ipc::{IpcSocket, get_socket_path},
    },
    error::{Error, Result},
    logging::{LoggingFormat, initialize_logging},
    storage::private_files::create_private_directory,
};
use serde_json::Value;
#[cfg(unix)]
use tokio::fs::create_dir_all;
#[cfg(unix)]
use tracing::debug;
use tracing::{Instrument, debug_span, error, info, warn};

use crate::{
    relay::run_cloud_relay,
    storage::locate_daemon_storage,
    vpn::{
        connect::connect_vpn,
        disconnect::disconnect_vpn,
        metrics::get_current_metrics,
        protection::{is_lockdown_enabled, restore_lockdown, set_lockdown},
        restore::{recover_interrupted_dns_override, try_restore_session},
        status::get_vpn_status,
    },
};

pub async fn run_daemon() -> Result<()> {
    initialize_logging("info", LoggingFormat::DETAILED);
    let socket_path = get_socket_path();

    #[cfg(unix)]
    if let Some(socket_dir) = socket_path.parent() {
        debug!("creating socket directory: {}", socket_dir.display());
        create_dir_all(socket_dir)
            .await
            .map_err(DaemonError::Socket)?;
    }

    ensure_data_directory_exists().await;
    restore_lockdown();
    let mut listener = IpcSocket::bind(socket_path.clone()).await?;
    drop(tokio::spawn(run_cloud_relay()));

    recover_interrupted_dns_override();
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

async fn ensure_data_directory_exists() {
    let storage = match locate_daemon_storage() {
        Ok(storage) => storage,
        Err(error) => {
            warn!(%error, "data directory not resolved");
            return;
        }
    };
    let data_directory = storage.data_directory();
    if let Err(error) = create_private_directory(data_directory).await {
        warn!(%error, path = %data_directory.display(), "failed to create the data directory");
    }
}

#[cfg(test)]
mod tests;
