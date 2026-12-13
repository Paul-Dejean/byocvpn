use std::{
    io::ErrorKind,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use byocvpn_core::{
    error::{ConfigurationError, DaemonError, Result},
    tunnel::TunnelState,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::{
    firewall::{
        Firewall, FirewallPolicy, IS_ENFORCED, SystemFirewall, TunnelPassage,
        build_system_firewall, decide_firewall_policy, enforce_firewall_policy,
    },
    storage::locate_daemon_storage,
    system::files::{FileSystem, SystemFileSystem},
    vpn::tunnel_manager::lock_tunnel_manager,
};

static SYSTEM_SESSION_PROTECTION: SystemSessionProtection =
    SessionProtection::new(build_system_firewall(), SystemFileSystem);

pub type SystemSessionProtection = SessionProtection<SystemFirewall, SystemFileSystem>;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedLockdown {
    pub enabled: bool,
}

#[derive(Debug)]
pub struct SessionProtection<W, F> {
    firewall: W,
    files: F,
    lockdown_enabled: AtomicBool,
    session_blocked: AtomicBool,
}

impl<W: Firewall, F: FileSystem> SessionProtection<W, F> {
    pub const fn new(firewall: W, files: F) -> Self {
        Self {
            firewall,
            files,
            lockdown_enabled: AtomicBool::new(false),
            session_blocked: AtomicBool::new(false),
        }
    }

    pub fn restore_lockdown(&self, lockdown_path: &Path) {
        let persisted_lockdown = read_persisted_lockdown_from(&self.files, lockdown_path);
        self.lockdown_enabled
            .store(persisted_lockdown.enabled, Ordering::SeqCst);
        if !persisted_lockdown.enabled {
            return;
        }
        match self.enforce_policy(&self.decide_idle_policy()) {
            Ok(()) => info!("lockdown restored"),
            Err(error) => warn!(error = %error.describe(), "failed to restore lockdown"),
        }
    }

    pub fn set_lockdown(
        &self,
        lockdown_path: &Path,
        enabled: bool,
        has_tunnel: bool,
    ) -> Result<()> {
        write_persisted_lockdown_to(&self.files, lockdown_path, PersistedLockdown { enabled })?;
        self.lockdown_enabled.store(enabled, Ordering::SeqCst);
        if !has_tunnel && !self.is_session_blocked() {
            self.enforce_policy(&self.decide_idle_policy())?;
        }
        info!(enabled, "lockdown changed");
        Ok(())
    }

    pub fn is_lockdown_enabled(&self) -> bool {
        self.lockdown_enabled.load(Ordering::SeqCst)
    }

    pub fn is_session_blocked(&self) -> bool {
        self.session_blocked.load(Ordering::SeqCst)
    }

    pub fn protect_session(&self, passage: TunnelPassage) -> Result<()> {
        self.enforce_policy(&decide_firewall_policy(
            TunnelState::Connected,
            self.is_lockdown_enabled(),
            Some(passage),
        ))
    }

    pub fn mark_session_established(&self) {
        self.session_blocked.store(false, Ordering::SeqCst);
    }

    pub fn block_session(&self) {
        self.session_blocked.store(true, Ordering::SeqCst);
        let policy = decide_firewall_policy(TunnelState::Blocked, self.is_lockdown_enabled(), None);
        match self.enforce_policy(&policy) {
            Ok(()) => info!("session blocked"),
            Err(error) => warn!(error = %error.describe(), "failed to block the session"),
        }
    }

    pub fn end_session(&self) {
        self.session_blocked.store(false, Ordering::SeqCst);
        if let Err(error) = self.enforce_policy(&self.decide_idle_policy()) {
            warn!(error = %error.describe(), "failed to apply the idle firewall policy");
        }
    }

    fn enforce_policy(&self, policy: &FirewallPolicy) -> Result<()> {
        enforce_firewall_policy(&self.firewall, policy)
    }

    fn decide_idle_policy(&self) -> FirewallPolicy {
        decide_firewall_policy(TunnelState::Disconnected, self.is_lockdown_enabled(), None)
    }
}

pub fn restore_lockdown() {
    let Ok(storage) = locate_daemon_storage() else {
        return;
    };
    SYSTEM_SESSION_PROTECTION.restore_lockdown(&storage.lockdown_file());
}

pub fn set_lockdown(enabled: bool) -> Result<()> {
    if !IS_ENFORCED {
        return Err(DaemonError::Unsupported {
            operation: "lockdown",
        }
        .into());
    }
    let has_tunnel = lock_tunnel_manager()?.is_some();
    SYSTEM_SESSION_PROTECTION.set_lockdown(
        &locate_daemon_storage()?.lockdown_file(),
        enabled,
        has_tunnel,
    )
}

pub fn is_lockdown_enabled() -> bool {
    SYSTEM_SESSION_PROTECTION.is_lockdown_enabled()
}

pub fn is_session_blocked() -> bool {
    SYSTEM_SESSION_PROTECTION.is_session_blocked()
}

pub fn protect_session(passage: TunnelPassage) -> Result<()> {
    SYSTEM_SESSION_PROTECTION.protect_session(passage)
}

pub fn mark_session_established() {
    SYSTEM_SESSION_PROTECTION.mark_session_established();
}

pub fn block_session() {
    SYSTEM_SESSION_PROTECTION.block_session();
}

pub fn end_session() {
    SYSTEM_SESSION_PROTECTION.end_session();
}

pub fn read_persisted_lockdown_from<F: FileSystem>(files: &F, path: &Path) -> PersistedLockdown {
    match files.read_to_string(&path.to_string_lossy()) {
        Ok(json) => parse_persisted_lockdown(&json),
        Err(error) if error.kind() == ErrorKind::NotFound => PersistedLockdown::default(),
        Err(error) => {
            warn!(%error, path = %path.display(), "failed to read the lockdown file");
            PersistedLockdown::default()
        }
    }
}

pub fn write_persisted_lockdown_to<F: FileSystem>(
    files: &F,
    path: &Path,
    persisted_lockdown: PersistedLockdown,
) -> Result<()> {
    let json = serde_json::to_string(&persisted_lockdown)?;
    files
        .write_private(&path.to_string_lossy(), &json)
        .map_err(|source| {
            ConfigurationError::DataFile {
                operation: "write",
                path: path.to_path_buf(),
                source,
            }
            .into()
        })
}

pub fn parse_persisted_lockdown(json: &str) -> PersistedLockdown {
    serde_json::from_str(json).unwrap_or_default()
}

#[cfg(test)]
mod tests;
