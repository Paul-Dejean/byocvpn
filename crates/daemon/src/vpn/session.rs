use std::{io::ErrorKind, path::Path};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    error::{ConfigurationError, Result},
};
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::{
    storage::locate_daemon_storage,
    system::files::{FileSystem, SystemFileSystem},
};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedSession {
    pub instance_id: String,
    pub provider: CloudProviderName,
    pub region: String,
    pub public_ip_v4: Option<String>,
    pub public_ip_v6: Option<String>,
}

pub fn write_session(session: &PersistedSession) -> Result<()> {
    write_session_to(
        &SystemFileSystem,
        &locate_daemon_storage()?.session_file(),
        session,
    )
}

pub fn clear_session() -> Result<()> {
    clear_session_at(&SystemFileSystem, &locate_daemon_storage()?.session_file())
}

pub fn read_session() -> Option<PersistedSession> {
    read_session_from(
        &SystemFileSystem,
        &locate_daemon_storage().ok()?.session_file(),
    )
}

pub fn write_session_to<F: FileSystem>(
    files: &F,
    path: &Path,
    session: &PersistedSession,
) -> Result<()> {
    let json = serde_json::to_string(session)?;
    files
        .write_private(&path.to_string_lossy(), &json)
        .map_err(|source| ConfigurationError::DataFile {
            operation: "write",
            path: path.to_path_buf(),
            source,
        })?;
    debug!(path = %path.display(), "session persisted");
    Ok(())
}

pub fn clear_session_at<F: FileSystem>(files: &F, path: &Path) -> Result<()> {
    match files.remove_file(&path.to_string_lossy()) {
        Ok(()) => {
            debug!("session file cleared");
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(source) => Err(ConfigurationError::DataFile {
            operation: "remove",
            path: path.to_path_buf(),
            source,
        }
        .into()),
    }
}

pub fn read_session_from<F: FileSystem>(files: &F, path: &Path) -> Option<PersistedSession> {
    let json = match files.read_to_string(&path.to_string_lossy()) {
        Ok(json) => json,
        Err(error) if error.kind() == ErrorKind::NotFound => return None,
        Err(error) => {
            warn!(%error, path = %path.display(), "failed to read session file");
            return None;
        }
    };
    parse_session(&json, path)
}

pub fn parse_session(json: &str, path: &Path) -> Option<PersistedSession> {
    match serde_json::from_str(json) {
        Ok(session) => Some(session),
        Err(error) => {
            warn!(%error, path = %path.display(), "ignoring unreadable session file");
            None
        }
    }
}

#[cfg(test)]
mod tests;
