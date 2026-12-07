use byocvpn_core::tunnel::VpnStatus;
use serde::Serialize;
use tauri::AppHandle;
use tauri_specta::Event;
use tracing::warn;

use crate::platform;

#[derive(Clone, Serialize, specta::Type, Event)]
#[tauri_specta(event_name = "vpn-status")]
pub struct VpnStatusEvent(pub VpnStatus);

#[derive(Clone, Serialize, specta::Type, Event)]
#[tauri_specta(event_name = "instance-auto-terminated")]
#[serde(rename_all = "camelCase")]
pub struct InstanceAutoTerminatedEvent {
    pub instance_id: String,
}

pub fn publish_vpn_status(app_handle: &AppHandle, vpn_status: &VpnStatus) {
    platform::show_vpn_status(app_handle, vpn_status);
    if let Err(error) = VpnStatusEvent(vpn_status.clone()).emit(app_handle) {
        warn!(%error, "failed to emit vpn-status");
    }
}
