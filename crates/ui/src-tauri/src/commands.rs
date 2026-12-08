#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands command arguments to the handler by value"
)]

pub mod credentials;
pub mod provider_setup;
pub mod servers;
pub mod settings;
pub mod vpn;
