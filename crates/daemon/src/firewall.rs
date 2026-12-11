pub mod linux;
pub mod macos;
pub mod windows;
#[cfg(target_os = "windows")]
mod windows_wfp;

use std::net::IpAddr;

use byocvpn_core::{error::Result, tunnel::TunnelState};

#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::system::command::SystemCommandRunner;
#[cfg(target_os = "macos")]
use crate::system::files::SystemFileSystem;

pub const IS_ENFORCED: bool = cfg!(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
));

#[cfg(target_os = "macos")]
pub type SystemFirewall = macos::PfFirewall<SystemCommandRunner, SystemFileSystem>;
#[cfg(target_os = "linux")]
pub type SystemFirewall = linux::IptablesFirewall<SystemCommandRunner>;
#[cfg(target_os = "windows")]
pub type SystemFirewall = windows_wfp::WfpFirewall;
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub type SystemFirewall = NoopFirewall;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TunnelPassage {
    pub server_ip: IpAddr,
    pub interface_name: String,
    pub local_addresses: Vec<IpAddr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirewallPolicy {
    Open,
    Closed { passage: Option<TunnelPassage> },
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoopFirewall;

pub trait Firewall: Send + Sync {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()>;
    fn remove_rules(&self) -> Result<()>;
}

impl Firewall for NoopFirewall {
    fn apply_closed_rules(&self, _passage: Option<&TunnelPassage>) -> Result<()> {
        Ok(())
    }

    fn remove_rules(&self) -> Result<()> {
        Ok(())
    }
}

impl<T: Firewall + ?Sized> Firewall for &T {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()> {
        (**self).apply_closed_rules(passage)
    }

    fn remove_rules(&self) -> Result<()> {
        (**self).remove_rules()
    }
}

pub fn decide_firewall_policy(
    state: TunnelState,
    lockdown_enabled: bool,
    passage: Option<TunnelPassage>,
) -> FirewallPolicy {
    match state {
        TunnelState::Connected => FirewallPolicy::Closed { passage },
        TunnelState::Blocked => FirewallPolicy::Closed { passage: None },
        TunnelState::Disconnected if lockdown_enabled => FirewallPolicy::Closed { passage: None },
        TunnelState::Disconnected => FirewallPolicy::Open,
    }
}

pub fn enforce_firewall_policy<F: Firewall>(firewall: &F, policy: &FirewallPolicy) -> Result<()> {
    match policy {
        FirewallPolicy::Open => firewall.remove_rules(),
        FirewallPolicy::Closed { passage } => firewall.apply_closed_rules(passage.as_ref()),
    }
}

#[cfg(target_os = "macos")]
pub const fn build_system_firewall() -> SystemFirewall {
    SystemFirewall::new(SystemCommandRunner, SystemFileSystem)
}

#[cfg(target_os = "linux")]
pub const fn build_system_firewall() -> SystemFirewall {
    SystemFirewall::new(SystemCommandRunner)
}

#[cfg(target_os = "windows")]
pub const fn build_system_firewall() -> SystemFirewall {
    windows_wfp::WfpFirewall
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub const fn build_system_firewall() -> SystemFirewall {
    NoopFirewall
}

#[cfg(test)]
mod tests;
