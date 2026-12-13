use std::path::{Path, PathBuf};

use ini::{Error as IniError, Ini};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::{
    error::{CredentialsError, Result},
    storage::private_files::{create_private_directory, write_private_file},
};

const ACCOUNT_ID_FIELD: &str = "account_id";
const VERIFIED_AT_FIELD: &str = "verified_at";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ProviderIdentity {
    pub account_id: String,
    #[cfg_attr(feature = "specta", specta(type = String))]
    pub verified_at: Timestamp,
}

#[derive(Debug)]
pub struct CredentialStore {
    ini: Ini,
    path: PathBuf,
}

pub trait StoredCredentials: Sized {
    const CREDENTIALS_SECTION: &'static str;

    fn from_store(store: &CredentialStore) -> Result<Self>;
    fn write_to_store(&self, store: &mut CredentialStore);
}

impl ProviderIdentity {
    pub fn new(account_id: String) -> Self {
        Self {
            account_id,
            verified_at: Timestamp::now(),
        }
    }

    pub fn read_from_store(store: &CredentialStore, section: &str) -> Option<Self> {
        let account_id = store.get(section, ACCOUNT_ID_FIELD)?;
        let verified_at = store.get(section, VERIFIED_AT_FIELD)?.parse().ok()?;
        Some(Self {
            account_id: account_id.to_string(),
            verified_at,
        })
    }

    pub fn write_to_store(&self, store: &mut CredentialStore, section: &str) {
        store.set(section, ACCOUNT_ID_FIELD, &self.account_id);
        store.set(section, VERIFIED_AT_FIELD, &self.verified_at.to_string());
    }
}

impl CredentialStore {
    pub async fn open_in(data_directory: &Path) -> Result<Self> {
        let path = ensure_credentials_path(data_directory).await?;
        debug!("loading credentials from: {}", path.display());
        let ini = if path.exists() {
            let loaded = Ini::load_from_file(&path).map_err(|error| match error {
                IniError::Io(io_error) => CredentialsError::FileRead(io_error),
                IniError::Parse(parse_error) => CredentialsError::InvalidFormat(parse_error),
            })?;
            debug!("credentials file loaded successfully");
            loaded
        } else {
            debug!("no credentials file found, starting with empty store");
            Ini::new()
        };
        Ok(Self { ini, path })
    }

    pub fn save(&self) -> Result<()> {
        debug!("saving credentials to: {}", self.path.display());
        let mut contents = Vec::new();
        self.ini
            .write_to(&mut contents)
            .map_err(CredentialsError::FileSave)?;
        write_private_file(&self.path, &contents).map_err(CredentialsError::FileSave)?;
        debug!("credentials saved successfully");
        Ok(())
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.ini.section(Some(section))?.get(key)
    }

    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        self.ini.with_section(Some(section)).set(key, value);
    }

    pub fn require(&self, section: &str, key: &str) -> Result<String> {
        self.get(section, key)
            .map(ToString::to_string)
            .ok_or_else(|| {
                CredentialsError::MissingField {
                    field: key.to_string(),
                }
                .into()
            })
    }

    pub fn delete_section(&mut self, section: &str) {
        self.ini.delete(Some(section));
    }
}

async fn ensure_credentials_path(data_directory: &Path) -> Result<PathBuf> {
    let directory = data_directory.to_path_buf();
    create_private_directory(&directory)
        .await
        .map_err(|source| CredentialsError::Directory {
            operation: "create",
            path: directory.clone(),
            source,
        })?;
    Ok(directory.join("credentials"))
}

#[cfg(test)]
mod tests;
