use tauri::{AppHandle, async_runtime, plugin::PermissionState};
use tauri_plugin_notification::NotificationExt;
use tracing::warn;

pub fn show_notification(app_handle: &AppHandle, title: &str, body: &str) {
    if let Err(error) = app_handle
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show()
    {
        warn!(%error, "failed to show notification");
    }
}

pub async fn request_notification_permission(app_handle: &AppHandle) -> bool {
    let app_handle = app_handle.clone();
    let outcome =
        async_runtime::spawn_blocking(move || app_handle.notification().request_permission()).await;
    match outcome {
        Ok(Ok(permission_state)) => matches!(permission_state, PermissionState::Granted),
        Ok(Err(error)) => {
            warn!(%error, "failed to request notification permission");
            false
        }
        Err(error) => {
            warn!(%error, "notification permission request not completed");
            false
        }
    }
}
