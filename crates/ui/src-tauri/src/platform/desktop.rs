use std::{env, error::Error as StdError, result::Result as StdResult};

use byocvpn_app::open_app_context;
use byocvpn_core::{
    daemon::cloud_relay::{PROXY_ENVIRONMENT_VARIABLE, build_relay_proxy_url},
    error::{DaemonError, Result},
    logging::{LoggingFormat, initialize_logging},
    tunnel::VpnStatus,
};
use tauri::{App, AppHandle, Builder, Manager, RunEvent, Window, WindowEvent, Wry};
use tracing::warn;

#[cfg(target_os = "macos")]
use crate::platform::notifications::request_permission_for_enabled_notifications;

mod tray;
mod vpn_status;
pub use vpn_status::{start_status_stream, start_status_subscription, stop_status_stream};

pub fn prepare_environment() {
    unsafe {
        env::set_var(PROXY_ENVIRONMENT_VARIABLE, build_relay_proxy_url());
    }
}

pub fn initialize_logger() {
    initialize_logging("info", LoggingFormat::DETAILED);
}

pub fn configure_builder(builder: Builder<Wry>) -> Builder<Wry> {
    builder.on_window_event(hide_window_instead_of_closing)
}

pub fn set_up_application(app: &App) -> StdResult<(), Box<dyn StdError>> {
    let context = open_app_context()?;
    #[cfg(target_os = "macos")]
    request_permission_for_enabled_notifications(
        app.handle(),
        &context.settings.load_notification_settings(),
    );
    app.manage(context);
    tray::build_tray(app.handle())?;
    Ok(())
}

pub fn show_vpn_status(app_handle: &AppHandle, vpn_status: &VpnStatus) {
    tray::update_tray(app_handle, vpn_status);
}

pub fn open_system_vpn_settings(_app_handle: &AppHandle) -> Result<()> {
    Err(DaemonError::Unsupported {
        operation: "opening the system VPN settings",
    }
    .into())
}

#[cfg(target_os = "macos")]
pub fn handle_run_event(app_handle: &AppHandle, event: &RunEvent) {
    if let RunEvent::Reopen { .. } = event {
        tray::show_main_window(app_handle);
    }
}

#[cfg(not(target_os = "macos"))]
pub const fn handle_run_event(_app_handle: &AppHandle, _event: &RunEvent) {}

fn hide_window_instead_of_closing(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        if let Err(error) = window.hide() {
            warn!(%error, "failed to hide the main window");
        }
    }
}
