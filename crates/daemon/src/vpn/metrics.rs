use std::sync::Arc;

use byocvpn_core::{
    daemon::ipc::{IpcSocket, IpcStream, get_metrics_socket_path},
    tunnel::{TunnelMetrics, TunnelRateTracker},
};
use tokio::{
    sync::{RwLock, watch},
    task::JoinHandle,
    time::{Duration, interval},
};
use tracing::{debug, warn};

use crate::vpn::tunnel_manager::TUNNEL_MANAGER;

pub async fn get_current_metrics() -> Option<TunnelMetrics> {
    let shared_metrics = {
        let manager = TUNNEL_MANAGER.lock().ok()?;
        Arc::clone(&manager.as_ref()?.metrics)
    };

    let current_metrics = *shared_metrics.read().await;
    Some(current_metrics)
}

pub(crate) fn spawn_metrics_task(
    metrics: Arc<RwLock<TunnelMetrics>>,
    mut metrics_shutdown_rx: watch::Receiver<()>,
) -> JoinHandle<()> {
    let metrics_socket_path = get_metrics_socket_path();

    tokio::spawn(async move {
        let mut listener = match IpcSocket::bind(metrics_socket_path.clone()).await {
            Ok(listener) => {
                debug!(
                    "created metrics socket at {}",
                    metrics_socket_path.to_string_lossy()
                );
                listener
            }
            Err(error) => {
                warn!(%error, "failed to create metrics socket");
                return;
            }
        };

        let mut interval = interval(Duration::from_secs(1));
        let mut rate_tracker = TunnelRateTracker::new();
        let mut connected_stream: Option<IpcStream> = None;

        loop {
            tokio::select! {
                Ok(stream) = listener.accept() => {
                    debug!("client connected to metrics stream");
                    connected_stream = Some(stream);
                }

                _ = interval.tick() => {
                    if let Some(stream) = connected_stream.as_mut() {
                        let current_metrics = *metrics.read().await;
                        let snapshot = rate_tracker.sample(current_metrics);

                        if let Ok(json) = serde_json::to_string(&snapshot)
                            && (stream.write_all(json.as_bytes()).await.is_err()
                                || stream.write_all(b"\n").await.is_err())
                            {
                                debug!("client disconnected");
                                connected_stream = None;
                            }
                    }
                }

                _ = metrics_shutdown_rx.changed() => {
                    debug!("stopping metrics streamer");
                    break;
                }
            }
        }
    })
}

#[cfg(test)]
mod tests;
