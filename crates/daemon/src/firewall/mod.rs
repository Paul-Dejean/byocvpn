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
pub const fn system_firewall() -> SystemFirewall {
    SystemFirewall::new(SystemCommandRunner, SystemFileSystem)
}

#[cfg(target_os = "linux")]
pub const fn system_firewall() -> SystemFirewall {
    SystemFirewall::new(SystemCommandRunner)
}

#[cfg(target_os = "windows")]
pub const fn system_firewall() -> SystemFirewall {
    windows_wfp::WfpFirewall
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub const fn system_firewall() -> SystemFirewall {
    NoopFirewall
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    fn sample_passage() -> TunnelPassage {
        TunnelPassage {
            server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
            interface_name: "utun7".to_string(),
            local_addresses: vec![IpAddr::V4(Ipv4Addr::new(10, 66, 66, 2))],
        }
    }

    #[test]
    fn a_connected_session_is_closed_around_its_tunnel() {
        assert_eq!(
            decide_firewall_policy(TunnelState::Connected, false, Some(sample_passage())),
            FirewallPolicy::Closed {
                passage: Some(sample_passage())
            }
        );
    }

    #[test]
    fn a_blocked_session_is_closed_with_no_way_out_even_if_a_tunnel_is_named() {
        assert_eq!(
            decide_firewall_policy(TunnelState::Blocked, false, Some(sample_passage())),
            FirewallPolicy::Closed { passage: None }
        );
    }

    #[test]
    fn no_session_leaves_the_firewall_open_unless_lockdown_is_enabled() {
        assert_eq!(
            decide_firewall_policy(TunnelState::Disconnected, false, None),
            FirewallPolicy::Open
        );
        assert_eq!(
            decide_firewall_policy(TunnelState::Disconnected, true, None),
            FirewallPolicy::Closed { passage: None }
        );
    }

    #[test]
    fn lockdown_does_not_change_the_policy_of_a_live_session() {
        assert_eq!(
            decide_firewall_policy(TunnelState::Connected, true, Some(sample_passage())),
            decide_firewall_policy(TunnelState::Connected, false, Some(sample_passage())),
        );
    }
}
