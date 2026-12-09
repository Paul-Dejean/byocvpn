use std::sync::Once;

use byocvpn_core::storage::settings::NotificationSettings;
use mac_notification_sys::{Notification as LegacyNotification, set_application};
use notify_rust::{Notification, request_auth};
use tauri::{AppHandle, async_runtime, is_dev};
use tracing::{info, warn};

const DEVELOPMENT_SENDER_BUNDLE_IDENTIFIER: &str = "com.apple.Terminal";

static DEVELOPMENT_SENDER: Once = Once::new();

pub fn show_notification(_app_handle: &AppHandle, title: &str, body: &str) {
    if is_dev() {
        show_development_notification(title, body);
        return;
    }
    let mut notification = Notification::new();
    notification.summary(title).body(body);
    async_runtime::spawn(async move {
        if let Err(error) = notification.show_async().await {
            warn!(%error, "failed to show notification");
        }
    });
}

pub async fn request_notification_permission(_app_handle: &AppHandle) -> bool {
    if is_dev() {
        return true;
    }
    match request_auth().await {
        Ok(granted) => {
            info!(granted, "notification permission requested");
            granted
        }
        Err(error) => {
            warn!(%error, "failed to request notification permission");
            false
        }
    }
}

pub fn request_permission_for_enabled_notifications(
    app_handle: &AppHandle,
    settings: &NotificationSettings,
) {
    if !settings.notification_enabled {
        return;
    }
    let app_handle = app_handle.clone();
    async_runtime::spawn(async move {
        request_notification_permission(&app_handle).await;
    });
}

fn show_development_notification(title: &str, body: &str) {
    let title = title.to_owned();
    let body = body.to_owned();
    async_runtime::spawn_blocking(move || {
        DEVELOPMENT_SENDER.call_once(|| {
            if let Err(error) = set_application(DEVELOPMENT_SENDER_BUNDLE_IDENTIFIER) {
                warn!(%error, "notification sender not set");
            }
        });
        if let Err(error) = LegacyNotification::new()
            .title(&title)
            .message(&body)
            .send()
        {
            warn!(%error, "failed to show notification");
        }
    });
}
