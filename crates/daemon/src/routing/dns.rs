pub mod linux;
pub mod macos;
pub mod monitor;
#[cfg(windows)]
pub mod windows;

use std::{io::Result as IoResult, time::Duration};

#[cfg(target_os = "macos")]
use byocvpn_core::config::dns_recovery_file_path;
use byocvpn_core::error::Result;

#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::system::command::SystemCommandRunner;
#[cfg(target_os = "macos")]
use crate::system::files::SystemFileSystem;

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
    const ENFORCEMENT_INTERVAL: Option<Duration> = None;

    fn restore_previous_dns_configuration(&mut self) -> IoResult<()>;

    fn enforce_override(&mut self) -> Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub fn system_dns_configurator() -> SystemDnsConfigurator {
    SystemDnsConfigurator::new(
        SystemCommandRunner,
        SystemFileSystem,
        dns_recovery_file_path().ok(),
    )
}

#[cfg(target_os = "linux")]
pub const fn system_dns_configurator() -> SystemDnsConfigurator {
    SystemDnsConfigurator::new(SystemCommandRunner)
}

#[cfg(windows)]
pub const fn system_dns_configurator() -> SystemDnsConfigurator {
    windows::NrptDns
}
