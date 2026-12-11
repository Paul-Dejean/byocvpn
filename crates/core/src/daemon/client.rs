use std::{net::SocketAddr, path::Path, time::Duration};

use async_trait::async_trait;
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::time::timeout;
use tracing::debug;

use crate::{
    cloud_provider::CloudProviderName,
    daemon::ipc::{IpcStream, get_socket_path},
    error::{DaemonError, Error, ErrorPayload, Result},
    tunnel::VpnStatus,
};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VpnConnectParams {
    pub instance_id: String,
    pub private_key: Vec<u8>,
    pub public_key: Vec<u8>,
    pub server_endpoint: SocketAddr,
    pub private_ipv4: IpNet,
    pub private_ipv6: IpNet,
    pub dns_servers: Vec<String>,
    pub region: String,
    pub provider: CloudProviderName,
    pub public_ip_v4: Option<String>,
    pub public_ip_v6: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DaemonCommand {
    Connect(Box<VpnConnectParams>),
    Disconnect,
    Status,
    Stats,
    HealthCheck,
    SetLockdown { enabled: bool },
    GetLockdown,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", content = "payload", rename_all = "snake_case")]
pub enum DaemonResponse {
    Ok(Value),
    Err(ErrorPayload),
}

#[async_trait]
pub trait DaemonClient: Send + Sync {
    async fn send_command(&self, command: DaemonCommand) -> Result<Value>;
    async fn is_daemon_running(&self) -> bool;
}

#[derive(Debug, Clone, Copy)]
pub struct IpcDaemonClient;

#[async_trait]
impl DaemonClient for IpcDaemonClient {
    async fn send_command(&self, command: DaemonCommand) -> Result<Value> {
        if !self.is_daemon_running().await {
            return Err(DaemonError::NotRunning.into());
        }
        request_daemon(&get_socket_path(), &command, COMMAND_TIMEOUT).await
    }

    async fn is_daemon_running(&self) -> bool {
        is_daemon_answering(&get_socket_path(), HEALTH_CHECK_TIMEOUT).await
    }
}

pub async fn fetch_vpn_status(client: &dyn DaemonClient) -> Result<VpnStatus> {
    if !client.is_daemon_running().await {
        return Ok(VpnStatus::disconnected());
    }

    let response = client.send_command(DaemonCommand::Status).await?;
    Ok(serde_json::from_value(response)?)
}

pub async fn request_daemon(
    daemon_socket_path: &Path,
    command: &DaemonCommand,
    answer_timeout: Duration,
) -> Result<Value> {
    let Ok(response) = timeout(
        answer_timeout,
        exchange_with_daemon(daemon_socket_path, command),
    )
    .await
    else {
        return Err(DaemonError::Timeout.into());
    };
    response
}

pub async fn is_daemon_answering(daemon_socket_path: &Path, answer_timeout: Duration) -> bool {
    match request_daemon(
        daemon_socket_path,
        &DaemonCommand::HealthCheck,
        answer_timeout,
    )
    .await
    {
        Ok(_) => {
            debug!(
                "daemon is healthy at {}",
                daemon_socket_path.to_string_lossy()
            );
            true
        }
        Err(error) => {
            debug!(%error, "daemon did not respond to health check");
            false
        }
    }
}

async fn exchange_with_daemon(daemon_socket_path: &Path, command: &DaemonCommand) -> Result<Value> {
    let mut stream = IpcStream::connect(daemon_socket_path).await?;
    debug!(
        "connected to daemon at {}",
        daemon_socket_path.to_string_lossy()
    );

    let serialized_command = serde_json::to_string(command)?;
    stream.send_message(&serialized_command).await?;

    let raw_response = stream
        .read_message()
        .await?
        .ok_or(DaemonError::EmptyResponse)?;

    match serde_json::from_str::<DaemonResponse>(&raw_response)? {
        DaemonResponse::Ok(value) => Ok(value),
        DaemonResponse::Err(payload) => Err(Error::Remote(payload)),
    }
}

#[cfg(test)]
mod tests;
