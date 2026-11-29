use byocvpn_core::{
    app_context::AppContext,
    error::{DaemonError, Result},
    metrics_stream,
    tunnel::{ConnectedInstance, TunnelState, VpnStatus},
};
use tauri::{AppHandle, Manager};

use crate::vpn_backend::publish_vpn_status;

const TUNNEL_DROPPED_MESSAGE: &str = "VPN tunnel dropped. Kill switch is blocking all traffic.";

pub fn start_status_stream(
    app_handle: &AppHandle,
    connected_instance: ConnectedInstance,
    connected_at: Option<u64>,
) -> Result<()> {
    let status_handle = app_handle.clone();
    let last_connected = connected_instance.clone();
    metrics_stream::start(connected_instance, connected_at, move |vpn_status| {
        publish_vpn_status(
            &status_handle,
            &mark_dropped_tunnel(vpn_status, &last_connected),
        );
    })
}

pub fn start_status_subscription(
    app_handle: &AppHandle,
    connected_instance: ConnectedInstance,
    connected_at: Option<u64>,
) -> Result<()> {
    let instance_id = connected_instance.instance_id.clone();
    let status_handle = app_handle.clone();
    let ledger_handle = app_handle.clone();
    let last_connected = connected_instance.clone();

    metrics_stream::start_with_persistence(
        connected_instance,
        connected_at,
        move |vpn_status| {
            publish_vpn_status(
                &status_handle,
                &mark_dropped_tunnel(vpn_status, &last_connected),
            );
        },
        move |bytes_sent, bytes_received| {
            ledger_handle.state::<AppContext>().ledger.update_metrics(
                &instance_id,
                bytes_sent,
                bytes_received,
            );
        },
    )
}

pub fn stop_status_stream() -> Result<()> {
    metrics_stream::stop()
}

pub fn open_system_vpn_settings(_app_handle: &AppHandle) -> Result<()> {
    Err(DaemonError::Unsupported {
        operation: "opening the system VPN settings",
    }
    .into())
}

fn mark_dropped_tunnel(vpn_status: VpnStatus, last_connected: &ConnectedInstance) -> VpnStatus {
    if vpn_status.is_connected() {
        return vpn_status;
    }
    VpnStatus {
        state: TunnelState::Blocked,
        instance: Some(last_connected.clone()),
        metrics: None,
        connected_at: None,
        connection_error: Some(TUNNEL_DROPPED_MESSAGE.to_string()),
    }
}
