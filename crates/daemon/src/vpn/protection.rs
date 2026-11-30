use std::{
    io::ErrorKind,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use byocvpn_core::{
    config::lockdown_file_path,
    error::{ConfigurationError, DaemonError, Result},
    tunnel::TunnelState,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::{
    firewall::{
        FirewallPolicy, IS_ENFORCED, TunnelPassage, decide_firewall_policy,
        enforce_firewall_policy, system_firewall,
    },
    system::files::{FileSystem, SystemFileSystem},
    tunnel_manager::lock_tunnel_manager,
};

static LOCKDOWN_ENABLED: AtomicBool = AtomicBool::new(false);
static SESSION_BLOCKED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedLockdown {
    pub enabled: bool,
}

pub fn restore_lockdown() {
    let persisted_lockdown = read_persisted_lockdown();
    LOCKDOWN_ENABLED.store(persisted_lockdown.enabled, Ordering::SeqCst);
    if !persisted_lockdown.enabled {
        return;
    }
    match enforce_policy(&decide_idle_policy()) {
        Ok(()) => info!("lockdown restored"),
        Err(error) => warn!(error = %error.describe(), "failed to restore lockdown"),
    }
}

pub fn set_lockdown(enabled: bool) -> Result<()> {
    if !IS_ENFORCED {
        return Err(DaemonError::Unsupported {
            operation: "lockdown",
        }
        .into());
    }
    write_persisted_lockdown(PersistedLockdown { enabled })?;
    LOCKDOWN_ENABLED.store(enabled, Ordering::SeqCst);
    if !has_session()? {
        enforce_policy(&decide_idle_policy())?;
    }
    info!(enabled, "lockdown changed");
    Ok(())
}

pub fn is_lockdown_enabled() -> bool {
    LOCKDOWN_ENABLED.load(Ordering::SeqCst)
}

pub fn is_session_blocked() -> bool {
    SESSION_BLOCKED.load(Ordering::SeqCst)
}

pub fn protect_session(passage: TunnelPassage) -> Result<()> {
    enforce_policy(&decide_firewall_policy(
        TunnelState::Connected,
        is_lockdown_enabled(),
        Some(passage),
    ))
}

pub fn mark_session_established() {
    SESSION_BLOCKED.store(false, Ordering::SeqCst);
}

pub fn block_session() {
    SESSION_BLOCKED.store(true, Ordering::SeqCst);
    let policy = decide_firewall_policy(TunnelState::Blocked, is_lockdown_enabled(), None);
    match enforce_policy(&policy) {
        Ok(()) => info!("session blocked"),
        Err(error) => warn!(error = %error.describe(), "failed to block the session"),
    }
}

pub fn end_session() {
    SESSION_BLOCKED.store(false, Ordering::SeqCst);
    if let Err(error) = enforce_policy(&decide_idle_policy()) {
        warn!(error = %error.describe(), "failed to apply the idle firewall policy");
    }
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
        .write(&path.to_string_lossy(), &json)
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

fn enforce_policy(policy: &FirewallPolicy) -> Result<()> {
    enforce_firewall_policy(&system_firewall(), policy)
}

fn decide_idle_policy() -> FirewallPolicy {
    decide_firewall_policy(TunnelState::Disconnected, is_lockdown_enabled(), None)
}

fn has_session() -> Result<bool> {
    Ok(lock_tunnel_manager()?.is_some() || is_session_blocked())
}

fn read_persisted_lockdown() -> PersistedLockdown {
    let Ok(path) = lockdown_file_path() else {
        return PersistedLockdown::default();
    };
    read_persisted_lockdown_from(&SystemFileSystem, &path)
}

fn write_persisted_lockdown(persisted_lockdown: PersistedLockdown) -> Result<()> {
    write_persisted_lockdown_to(
        &SystemFileSystem,
        &lockdown_file_path()?,
        persisted_lockdown,
    )
}

#[cfg(test)]
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult};

    use super::*;
    use crate::system::test_support::InMemoryFileSystem;

    const LOCKDOWN_PATH: &str = "/state/lockdown.json";

    #[test]
    fn a_persisted_lockdown_round_trips_through_json() -> serde_json::Result<()> {
        let json = serde_json::to_string(&PersistedLockdown { enabled: true })?;

        assert_eq!(json, r#"{"enabled":true}"#);
        assert_eq!(
            parse_persisted_lockdown(&json),
            PersistedLockdown { enabled: true }
        );
        Ok(())
    }

    #[test]
    fn an_unreadable_lockdown_file_means_lockdown_is_off() {
        assert_eq!(
            parse_persisted_lockdown("not json"),
            PersistedLockdown { enabled: false }
        );
        assert_eq!(
            parse_persisted_lockdown("{}"),
            PersistedLockdown { enabled: false }
        );
    }

    #[test]
    fn a_written_lockdown_reads_back_identical() -> StdResult<(), Box<dyn StdError>> {
        let files = InMemoryFileSystem::new();
        let path = Path::new(LOCKDOWN_PATH);

        write_persisted_lockdown_to(&files, path, PersistedLockdown { enabled: true })?;

        assert_eq!(
            files.content_of(LOCKDOWN_PATH),
            Some(r#"{"enabled":true}"#.to_string())
        );
        assert_eq!(
            read_persisted_lockdown_from(&files, path),
            PersistedLockdown { enabled: true }
        );
        Ok(())
    }

    #[test]
    fn a_missing_lockdown_file_means_lockdown_is_off() {
        let files = InMemoryFileSystem::new();

        assert_eq!(
            read_persisted_lockdown_from(&files, Path::new(LOCKDOWN_PATH)),
            PersistedLockdown::default()
        );
    }
}
