use std::{env, error::Error as StdError, path::Path, result::Result as StdResult, sync::Arc};

use android_logger::Config as AndroidLoggerConfig;
use byocvpn_app::open_app_context_with_daemon_client;
use byocvpn_core::{
    error::{DaemonError, Error, Result},
    storage::data_directory::set_data_directory,
    tunnel::VpnStatus,
};
use log::LevelFilter;
use tauri::{
    App, AppHandle, Builder, Manager, RunEvent, Wry, async_runtime,
    plugin::mobile::PluginInvokeError,
};
use tauri_plugin_android_vpn::AndroidVpnExt;
use tracing::warn;

use crate::platform::android::daemon_client::create_daemon_client;

mod daemon_client;
mod status_stream;
mod tunnel;
pub use status_stream::{start_status_stream, start_status_subscription, stop_status_stream};

const CERTIFICATE_DIRECTORY_VARIABLE: &str = "SSL_CERT_DIR";

const ANDROID_CERTIFICATE_DIRECTORIES: [&str; 2] = [
    "/apex/com.android.conscrypt/cacerts",
    "/system/etc/security/cacerts",
];

pub fn prepare_environment() {
    if env::var_os(CERTIFICATE_DIRECTORY_VARIABLE).is_some() {
        return;
    }
    let certificate_directory = ANDROID_CERTIFICATE_DIRECTORIES
        .iter()
        .find(|directory| Path::new(directory).is_dir());
    if let Some(certificate_directory) = certificate_directory {
        unsafe {
            env::set_var(CERTIFICATE_DIRECTORY_VARIABLE, certificate_directory);
        }
    }
}

pub fn initialize_logger() {
    android_logger::init_once(
        AndroidLoggerConfig::default()
            .with_max_level(LevelFilter::Info)
            .with_tag("ByocVPN"),
    );
}

pub fn configure_builder(builder: Builder<Wry>) -> Builder<Wry> {
    builder.plugin(tauri_plugin_android_vpn::init())
}

pub fn set_up_application(app: &App) -> StdResult<(), Box<dyn StdError>> {
    set_data_directory(app.path().app_data_dir()?);
    let daemon_client = create_daemon_client(app.handle());
    app.manage(open_app_context_with_daemon_client(Arc::new(
        daemon_client,
    ))?);
    Ok(())
}

pub const fn show_vpn_status(_app_handle: &AppHandle, _vpn_status: &VpnStatus) {}

pub fn open_system_vpn_settings(app_handle: &AppHandle) -> Result<()> {
    let vpn_service = app_handle.android_vpn().clone();
    async_runtime::spawn(async move {
        if let Err(error) = vpn_service.open_vpn_settings().await {
            warn!(%error, "failed to open the system VPN settings");
        }
    });
    Ok(())
}

pub const fn handle_run_event(_app_handle: &AppHandle, _event: &RunEvent) {}

fn convert_plugin_error(error: PluginInvokeError) -> Error {
    DaemonError::Plugin(Box::new(error)).into()
}
