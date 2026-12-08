#[cfg(desktop)]
mod desktop;
#[cfg(desktop)]
pub use desktop::{
    configure_builder, handle_run_event, initialize_logger, open_system_vpn_settings,
    prepare_environment, set_up_application, show_vpn_status, start_status_stream,
    start_status_subscription, stop_status_stream,
};

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{
    configure_builder, handle_run_event, initialize_logger, open_system_vpn_settings,
    prepare_environment, set_up_application, show_vpn_status, start_status_stream,
    start_status_subscription, stop_status_stream,
};
