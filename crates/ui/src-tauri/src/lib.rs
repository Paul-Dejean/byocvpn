mod bindings;
mod commands;
mod events;
mod instance_monitor;
mod observers;
mod platform;

use tracing::error;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    platform::prepare_environment();
    platform::initialize_logger();

    let specta_builder = bindings::build_specta_builder();

    #[cfg(all(debug_assertions, desktop))]
    bindings::refresh_typescript_bindings(&specta_builder);

    let invoke_handler = specta_builder.invoke_handler();

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());

    let builder = platform::configure_builder(builder)
        .setup(move |app| {
            platform::set_up_application(app)?;
            specta_builder.mount_events(app);
            instance_monitor::start_instance_monitor(app.handle().clone());
            Ok(())
        })
        .invoke_handler(invoke_handler);

    let app = match builder.build(tauri::generate_context!()) {
        Ok(app) => app,
        Err(error) => {
            error!(%error, "error while building tauri application");
            return;
        }
    };

    app.run(|app_handle, event| platform::handle_run_event(app_handle, &event));
}
