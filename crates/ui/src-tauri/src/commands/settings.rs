use std::path::PathBuf;

use byocvpn_core::{
    app_context::AppContext,
    error::{ConfigurationError, Error, Result},
    storage::settings::{AutoTerminateSettings, NotificationSettings, UiPreferences},
};
use tauri::{AppHandle, State};
use tokio::fs::write;
use tracing::debug;

use crate::platform;

#[tauri::command]
#[specta::specta]
pub fn get_notification_settings(context: State<'_, AppContext>) -> NotificationSettings {
    context.settings.load_notification_settings()
}

#[tauri::command]
#[specta::specta]
pub fn save_notification_settings(context: State<'_, AppContext>, settings: NotificationSettings) {
    context.settings.save_notification_settings(settings);
}

#[tauri::command]
#[specta::specta]
pub async fn request_notification_permission(app_handle: AppHandle) -> bool {
    platform::request_notification_permission(&app_handle).await
}

#[tauri::command]
#[specta::specta]
pub fn send_test_notification(app_handle: AppHandle) {
    platform::show_notification(&app_handle, "ByocVPN", "Notifications are working!");
}

#[tauri::command]
#[specta::specta]
pub fn get_auto_terminate_settings(context: State<'_, AppContext>) -> AutoTerminateSettings {
    context.settings.load_auto_terminate_settings()
}

#[tauri::command]
#[specta::specta]
pub fn save_auto_terminate_settings(
    context: State<'_, AppContext>,
    settings: AutoTerminateSettings,
) {
    context.settings.save_auto_terminate_settings(settings);
}

#[tauri::command]
#[specta::specta]
pub fn get_ui_preferences(context: State<'_, AppContext>) -> UiPreferences {
    context.settings.load_ui_preferences()
}

#[tauri::command]
#[specta::specta]
pub fn save_ui_preferences(context: State<'_, AppContext>, preferences: UiPreferences) {
    context.settings.save_ui_preferences(preferences);
}

#[tauri::command]
#[specta::specta]
pub async fn save_file(path: String, content: String) -> Result<()> {
    debug!("writing file: {path}");
    write(&path, content).await.map_err(|source| -> Error {
        ConfigurationError::DataFile {
            operation: "write",
            path: PathBuf::from(&path),
            source,
        }
        .into()
    })
}
