use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use byocvpn_core::{
    app_context::AppContext,
    error::Result,
    tunnel::{ConnectedInstance, TunnelMetrics, TunnelRateTracker, TunnelState, VpnStatus},
};
use tauri::{AppHandle, Manager, async_runtime};
use tauri_plugin_android_vpn::AndroidVpnExt;
use tokio::time::interval;
use tracing::warn;

use crate::{
    events::publish_vpn_status,
    platform::android::tunnel::{block_dropped_session, disconnect_tunnel, read_tunnel_status},
};

const STATUS_INTERVAL: Duration = Duration::from_secs(1);
const METRICS_PERSIST_INTERVAL: Duration = Duration::from_secs(60);

static STATUS_STREAM_GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn start_status_stream(
    app_handle: &AppHandle,
    connected_instance: ConnectedInstance,
    connected_at: Option<u64>,
) -> Result<()> {
    start_status_subscription(app_handle, connected_instance, connected_at)
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the desktop version of this platform function can fail"
)]
pub fn start_status_subscription(
    app_handle: &AppHandle,
    connected_instance: ConnectedInstance,
    _connected_at: Option<u64>,
) -> Result<()> {
    let generation = STATUS_STREAM_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let stream_handle = app_handle.clone();
    async_runtime::spawn(async move {
        run_status_stream(stream_handle, connected_instance, generation).await;
    });
    Ok(())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the desktop version of this platform function can fail"
)]
pub fn stop_status_stream() -> Result<()> {
    STATUS_STREAM_GENERATION.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

async fn run_status_stream(
    app_handle: AppHandle,
    connected_instance: ConnectedInstance,
    generation: u64,
) {
    let vpn_service = app_handle.android_vpn().clone();
    let mut ticker = interval(STATUS_INTERVAL);
    let mut rate_tracker = TunnelRateTracker::new();
    let mut last_persisted_at: Option<Instant> = None;

    loop {
        ticker.tick().await;
        if !is_current_status_stream(generation) {
            return;
        }

        let vpn_status = match read_tunnel_status(&vpn_service).await {
            Ok(vpn_status) => vpn_status,
            Err(error) => {
                warn!(%error, "failed to read the tunnel status");
                continue;
            }
        };
        if !is_current_status_stream(generation) {
            return;
        }

        match vpn_status.state {
            TunnelState::Connected => {}
            TunnelState::Blocked => {
                warn!("vpn tunnel dropped, blocking traffic until reconnect or disconnect");
                block_dropped_session(&vpn_service).await;
                publish_vpn_status(&app_handle, &vpn_status);
                return;
            }
            TunnelState::Disconnected => {
                warn!("vpn service no longer running, ending the session");
                if let Err(error) = disconnect_tunnel(&vpn_service).await {
                    warn!(%error, "failed to end the session");
                }
                publish_vpn_status(&app_handle, &vpn_status);
                return;
            }
        }

        let Some(raw_metrics) = vpn_status.metrics else {
            continue;
        };
        let smoothed_metrics = rate_tracker.sample(raw_metrics);
        persist_metrics_if_due(
            &app_handle,
            &connected_instance.instance_id,
            &smoothed_metrics,
            &mut last_persisted_at,
        );

        publish_vpn_status(
            &app_handle,
            &VpnStatus {
                metrics: Some(smoothed_metrics),
                ..vpn_status
            },
        );
    }
}

fn persist_metrics_if_due(
    app_handle: &AppHandle,
    instance_id: &str,
    metrics: &TunnelMetrics,
    last_persisted_at: &mut Option<Instant>,
) {
    let is_due = last_persisted_at
        .is_none_or(|persisted_at| persisted_at.elapsed() >= METRICS_PERSIST_INTERVAL);
    if !is_due {
        return;
    }
    *last_persisted_at = Some(Instant::now());
    app_handle.state::<AppContext>().ledger.update_metrics(
        instance_id,
        metrics.bytes_sent,
        metrics.bytes_received,
    );
}

fn is_current_status_stream(generation: u64) -> bool {
    STATUS_STREAM_GENERATION.load(Ordering::SeqCst) == generation
}
