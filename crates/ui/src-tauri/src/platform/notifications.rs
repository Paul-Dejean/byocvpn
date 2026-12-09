#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod plugin;

#[cfg(target_os = "macos")]
pub use macos::{
    request_notification_permission, request_permission_for_enabled_notifications,
    show_notification,
};
#[cfg(not(target_os = "macos"))]
pub use plugin::{request_notification_permission, show_notification};
