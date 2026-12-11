pub mod linux;
pub mod macos;
#[cfg(target_os = "macos")]
pub mod macos_settings_watcher;
pub mod monitor;
#[cfg(windows)]
pub mod windows;

use std::io::Result as IoResult;

use byocvpn_core::error::Result;
use tokio::sync::mpsc::UnboundedReceiver;
#[cfg(target_os = "macos")]
use tracing::warn;

#[cfg(target_os = "macos")]
use crate::storage::locate_daemon_storage;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::system::command::SystemCommandRunner;
#[cfg(target_os = "macos")]
use crate::system::files::SystemFileSystem;

#[cfg(target_os = "macos")]
pub type SystemDnsSettingsSubscription = macos_settings_watcher::DnsSettingsSubscription;
#[cfg(not(target_os = "macos"))]
pub type SystemDnsSettingsSubscription = ();

#[cfg(target_os = "macos")]
pub type SystemDnsConfigurator = macos::NetworksetupDns<SystemCommandRunner, SystemFileSystem>;
#[cfg(target_os = "linux")]
pub type SystemDnsConfigurator = linux::ResolvectlDns<SystemCommandRunner>;
#[cfg(windows)]
pub type SystemDnsConfigurator = windows::NrptDns;

pub type SystemDnsOverride =
    monitor::MonitoredDnsOverride<<SystemDnsConfigurator as DnsConfigurator>::Override>;

pub trait DnsConfigurator: Send + Sync {
    type Override: DnsOverride;

    fn override_system_dns(
        &self,
        interface_name: &str,
        dns_servers: &[&str],
    ) -> Result<Self::Override>;

    fn recover_interrupted_override(&self) -> IoResult<()>;
}

pub trait DnsOverride: Send {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()>;

    fn enforce_override(&mut self) -> Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub fn build_system_dns_configurator() -> SystemDnsConfigurator {
    SystemDnsConfigurator::new(
        SystemCommandRunner,
        SystemFileSystem,
        locate_daemon_storage()
            .ok()
            .map(|storage| storage.dns_recovery_file()),
    )
}

#[cfg(target_os = "linux")]
pub const fn build_system_dns_configurator() -> SystemDnsConfigurator {
    SystemDnsConfigurator::new(SystemCommandRunner)
}

#[cfg(windows)]
pub const fn build_system_dns_configurator() -> SystemDnsConfigurator {
    windows::NrptDns
}

#[cfg(target_os = "macos")]
pub fn watch_system_dns_settings() -> Option<(SystemDnsSettingsSubscription, UnboundedReceiver<()>)>
{
    match macos_settings_watcher::watch_dns_settings() {
        Ok(watched_settings) => Some(watched_settings),
        Err(error) => {
            warn!(%error, "dns settings not watched, the dns override is only applied once");
            None
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub const fn watch_system_dns_settings()
-> Option<(SystemDnsSettingsSubscription, UnboundedReceiver<()>)> {
    None
}
