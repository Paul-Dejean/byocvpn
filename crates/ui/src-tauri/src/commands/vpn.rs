use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::InstanceInfo,
    daemon::{
        client,
        session::{self, ConnectTarget},
    },
    error::{ConfigurationError, Error, Result},
    tunnel::VpnStatus,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tracing::warn;

use crate::{events::publish_vpn_status, instance_monitor::run_auto_terminate_check, platform};

const LOCKDOWN_CONTROL: LockdownControl = if cfg!(target_os = "android") {
    LockdownControl::System
} else if cfg!(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)) {
    LockdownControl::App
} else {
    LockdownControl::Unavailable
};

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LockdownControl {
    App,
    System,
    Unavailable,
}

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LockdownStatus {
    pub enabled: Option<bool>,
    pub control: LockdownControl,
}

#[tauri::command]
#[specta::specta]
pub async fn connect(instance: InstanceInfo, app_handle: AppHandle) -> Result<String> {
    let context = app_handle.state::<AppContext>();
    session::connect(&context, ConnectTarget::for_instance(&instance)).await?;
    publish_connected_status(&app_handle).await?;

    Ok(format!(
        "Connected to instance {} successfully.",
        instance.id
    ))
}

#[tauri::command]
#[specta::specta]
pub async fn reconnect(app_handle: AppHandle) -> Result<()> {
    let context = app_handle.state::<AppContext>();
    session::reconnect(&context).await?;
    publish_connected_status(&app_handle).await
}

#[tauri::command]
#[specta::specta]
pub async fn disconnect(app_handle: AppHandle) -> Result<String> {
    platform::stop_status_stream()?;

    let context = app_handle.state::<AppContext>();
    session::disconnect(context.daemon_client.as_ref()).await?;

    publish_vpn_status(&app_handle, &VpnStatus::disconnected());

    run_auto_terminate_check(&app_handle).await;

    Ok("Disconnected successfully.".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_vpn_status(app_handle: AppHandle) -> Result<VpnStatus> {
    fetch_vpn_status(&app_handle).await
}

#[tauri::command]
#[specta::specta]
pub async fn subscribe_to_vpn_status(app_handle: AppHandle) -> Result<()> {
    let status = fetch_vpn_status(&app_handle).await?;
    let connected_instance = status.instance.ok_or_else(|| -> Error {
        ConfigurationError::InvalidValue {
            field: "vpn_status",
            reason: "not connected to VPN",
        }
        .into()
    })?;

    platform::start_status_subscription(&app_handle, connected_instance, status.connected_at)
}

#[tauri::command]
#[specta::specta]
pub async fn get_lockdown_status(app_handle: AppHandle) -> LockdownStatus {
    let context = app_handle.state::<AppContext>();
    let enabled = match session::fetch_lockdown(context.daemon_client.as_ref()).await {
        Ok(enabled) => Some(enabled),
        Err(error) => {
            warn!(error = %error.describe(), "failed to read the lockdown state");
            None
        }
    };
    LockdownStatus {
        enabled,
        control: LOCKDOWN_CONTROL,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn set_lockdown(enabled: bool, app_handle: AppHandle) -> Result<()> {
    let context = app_handle.state::<AppContext>();
    session::set_lockdown(context.daemon_client.as_ref(), enabled).await
}

#[tauri::command]
#[specta::specta]
pub fn open_system_vpn_settings(app_handle: AppHandle) -> Result<()> {
    platform::open_system_vpn_settings(&app_handle)
}

async fn publish_connected_status(app_handle: &AppHandle) -> Result<()> {
    let vpn_status = fetch_vpn_status(app_handle).await?;

    platform::stop_status_stream()?;
    if let Some(connected_instance) = vpn_status.instance.as_ref()
        && let Err(error) = platform::start_status_stream(
            app_handle,
            connected_instance.clone(),
            vpn_status.connected_at,
        )
    {
        warn!(error = %error.describe(), "failed to start metrics stream");
    }

    publish_vpn_status(app_handle, &vpn_status);
    Ok(())
}

pub async fn fetch_vpn_status(app_handle: &AppHandle) -> Result<VpnStatus> {
    let context = app_handle.state::<AppContext>();
    client::fetch_vpn_status(context.daemon_client.as_ref()).await
}
