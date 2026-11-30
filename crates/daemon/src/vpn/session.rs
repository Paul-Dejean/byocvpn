use std::{io::ErrorKind, path::Path};

use byocvpn_core::{
    cloud_provider::CloudProviderName,
    config::session_file_path,
    error::{ConfigurationError, Result},
};
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::system::files::{FileSystem, SystemFileSystem};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedSession {
    pub instance_id: String,
    pub provider: CloudProviderName,
    pub region: String,
    pub public_ip_v4: Option<String>,
    pub public_ip_v6: Option<String>,
}

pub fn write_session(session: &PersistedSession) -> Result<()> {
    write_session_to(&SystemFileSystem, &session_file_path()?, session)
}

pub fn clear_session() -> Result<()> {
    clear_session_at(&SystemFileSystem, &session_file_path()?)
}

pub fn read_session() -> Option<PersistedSession> {
    read_session_from(&SystemFileSystem, &session_file_path().ok()?)
}

pub fn write_session_to<F: FileSystem>(
    files: &F,
    path: &Path,
    session: &PersistedSession,
) -> Result<()> {
    let json = serde_json::to_string(session)?;
    files
        .write(&path.to_string_lossy(), &json)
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
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult};

    use super::*;
    use crate::system::test_support::InMemoryFileSystem;

    const SESSION_PATH: &str = "/state/session.json";

    fn sample_session() -> PersistedSession {
        PersistedSession {
            instance_id: "i-0123456789abcdef0".to_string(),
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: None,
        }
    }

    #[test]
    fn a_written_session_reads_back_identical() -> StdResult<(), Box<dyn StdError>> {
        let files = InMemoryFileSystem::new();
        let path = Path::new(SESSION_PATH);

        write_session_to(&files, path, &sample_session())?;

        assert_eq!(read_session_from(&files, path), Some(sample_session()));
        Ok(())
    }

    #[test]
    fn a_missing_session_file_means_no_session() {
        let files = InMemoryFileSystem::new();

        assert_eq!(read_session_from(&files, Path::new(SESSION_PATH)), None);
    }

    #[test]
    fn an_unreadable_session_file_is_ignored() {
        let files = InMemoryFileSystem::new().with_file(SESSION_PATH, "{not json");

        assert_eq!(read_session_from(&files, Path::new(SESSION_PATH)), None);
    }

    #[test]
    fn clearing_removes_the_file_and_tolerates_its_absence() -> StdResult<(), Box<dyn StdError>> {
        let files = InMemoryFileSystem::new();
        let path = Path::new(SESSION_PATH);
        write_session_to(&files, path, &sample_session())?;

        clear_session_at(&files, path)?;
        clear_session_at(&files, path)?;

        assert_eq!(files.content_of(SESSION_PATH), None);
        Ok(())
    }
}
