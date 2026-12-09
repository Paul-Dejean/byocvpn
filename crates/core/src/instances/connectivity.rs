use async_trait::async_trait;
use serde::Deserialize;
use tokio::{
    io::AsyncReadExt,
    time::{Duration as TokioDuration, timeout},
};
use tracing::debug;

use crate::{
    daemon::cloud_relay::connect_to_server,
    error::{Error, InstanceError, Result},
    managed_resources::WIREGUARD_PORT,
    retry::{RetryPolicy, retry_if},
};

const PROBE_MAX_ATTEMPTS: u32 = 30;
const PROBE_RETRY_DELAY_SECS: u64 = 10;
const PROBE_CONNECT_TIMEOUT_SECS: u64 = 3;
const PROBE_RETRY_POLICY: RetryPolicy = RetryPolicy::fixed(
    PROBE_MAX_ATTEMPTS,
    TokioDuration::from_secs(PROBE_RETRY_DELAY_SECS),
);

#[derive(Deserialize)]
struct ServerStatus {
    status: String,
    reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeStatus {
    Ready,
    Installing,
    Error(String),
}

#[async_trait]
pub trait ReadinessProbe: Send + Sync {
    async fn probe_status(&self, ip_address: &str) -> ProbeStatus;
}

#[derive(Debug, Clone, Copy)]
pub struct StatusPortProbe;

#[async_trait]
impl ReadinessProbe for StatusPortProbe {
    async fn probe_status(&self, ip_address: &str) -> ProbeStatus {
        probe_status_port(ip_address).await
    }
}

pub async fn wait_until_ready(probe: &dyn ReadinessProbe, ip_address: &str) -> Result<()> {
    retry_if(
        || async move {
            match probe.probe_status(ip_address).await {
                ProbeStatus::Ready => {
                    debug!("instance ready");
                    Ok(())
                }
                ProbeStatus::Error(reason) => {
                    Err(InstanceError::ReadinessProbeFailed { reason }.into())
                }
                ProbeStatus::Installing => {
                    debug!("not ready yet, retrying");
                    Err(InstanceError::ReadinessProbeTimedOut.into())
                }
            }
        },
        PROBE_RETRY_POLICY,
        |error| {
            matches!(
                error,
                Error::Instance(InstanceError::ReadinessProbeTimedOut)
            )
        },
    )
    .await
}

async fn probe_status_port(ip_address: &str) -> ProbeStatus {
    let address = format!("{ip_address}:{WIREGUARD_PORT}");

    let connect = timeout(
        TokioDuration::from_secs(PROBE_CONNECT_TIMEOUT_SECS),
        connect_to_server(&address),
    )
    .await;

    match connect {
        Ok(Ok(mut stream)) => {
            let mut buffer = Vec::new();
            match timeout(TokioDuration::from_secs(3), stream.read_to_end(&mut buffer)).await {
                Ok(Ok(_)) => {}
                Ok(Err(error)) => {
                    debug!(%error, "reading the status from {address} failed");
                }
                Err(_) => debug!("reading the status from {address} timed out"),
            }
            let raw = String::from_utf8_lossy(&buffer).trim().to_string();
            match serde_json::from_str::<ServerStatus>(&raw) {
                Ok(ServerStatus { status, .. }) if status == "ready" => ProbeStatus::Ready,
                Ok(ServerStatus { status, reason }) if status == "error" => {
                    ProbeStatus::Error(reason.unwrap_or_else(|| "unknown error".to_string()))
                }
                _ => ProbeStatus::Installing,
            }
        }
        _ => ProbeStatus::Installing,
    }
}
