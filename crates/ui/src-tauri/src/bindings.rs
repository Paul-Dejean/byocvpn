#[cfg(all(desktop, any(debug_assertions, test)))]
use specta_typescript::Typescript;
use tauri::Wry;
use tauri_specta::{Builder, Commands, Events, collect_commands, collect_events};
#[cfg(all(desktop, debug_assertions))]
use tracing::warn;

use crate::{
    commands::{credentials, provider_setup, servers, settings, vpn},
    events::{InstanceAutoTerminatedEvent, VpnStatusEvent},
};

#[cfg(all(desktop, any(debug_assertions, test)))]
const TYPESCRIPT_BINDINGS_PATH: &str = "../src/bindings.ts";

pub fn build_specta_builder() -> Builder<Wry> {
    Builder::<Wry>::new()
        .commands(build_specta_commands())
        .events(build_specta_events())
}

fn build_specta_commands() -> Commands<Wry> {
    collect_commands![
        credentials::get_credentials,
        credentials::save_credentials,
        credentials::get_provider_identity,
        credentials::delete_credentials,
        credentials::verify_permissions,
        servers::spawn_instance,
        servers::terminate_instance,
        servers::list_instances,
        credentials::has_profile,
        provider_setup::provision_account,
        provider_setup::enable_region,
        provider_setup::get_regions,
        vpn::connect,
        vpn::reconnect,
        vpn::disconnect,
        vpn::get_vpn_status,
        vpn::subscribe_to_vpn_status,
        servers::get_instance_pricing,
        servers::get_ledger,
        settings::save_file,
        servers::list_active_spawn_jobs,
        servers::dismiss_spawn_job,
        provider_setup::get_enabled_regions,
        settings::get_notification_settings,
        settings::save_notification_settings,
        settings::request_notification_permission,
        settings::send_test_notification,
        settings::get_auto_terminate_settings,
        settings::save_auto_terminate_settings,
        vpn::get_lockdown_status,
        vpn::set_lockdown,
        vpn::open_system_vpn_settings,
        settings::get_ui_preferences,
        settings::save_ui_preferences,
    ]
}

fn build_specta_events() -> Events {
    collect_events![VpnStatusEvent, InstanceAutoTerminatedEvent]
}

#[cfg(all(desktop, debug_assertions))]
pub fn refresh_typescript_bindings(specta_builder: &Builder<Wry>) {
    if let Err(error) = export_typescript_bindings(specta_builder) {
        warn!(%error, "failed to export TypeScript bindings");
    }
}

#[cfg(all(desktop, any(debug_assertions, test)))]
fn export_typescript_bindings(
    specta_builder: &Builder<Wry>,
) -> Result<(), specta_typescript::Error> {
    specta_builder.export(Typescript::default(), TYPESCRIPT_BINDINGS_PATH)
}

#[cfg(test)]
mod tests;
