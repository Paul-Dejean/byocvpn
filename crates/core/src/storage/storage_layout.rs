use std::path::{Path, PathBuf};

use tokio::fs::{create_dir_all, try_exists};
use tracing::debug;

use crate::{
    cloud_provider::CloudProviderName,
    error::{ConfigurationError, Result},
    managed_resources::ResourceNamespace,
};

const CONFIGS_DIRECTORY_NAME: &str = "configs";
const SESSION_FILE_NAME: &str = "session.json";
const LOCKDOWN_FILE_NAME: &str = "lockdown.json";
const DNS_RECOVERY_FILE_NAME: &str = "dns-recovery.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageLayout {
    data_directory: PathBuf,
}

impl StorageLayout {
    pub const fn rooted_at(data_directory: PathBuf) -> Self {
        Self { data_directory }
    }

    pub fn data_directory(&self) -> &Path {
        &self.data_directory
    }

    pub fn configs_directory(&self) -> PathBuf {
        self.data_directory.join(CONFIGS_DIRECTORY_NAME)
    }

    pub fn session_file(&self) -> PathBuf {
        self.data_directory.join(SESSION_FILE_NAME)
    }

    pub fn lockdown_file(&self) -> PathBuf {
        self.data_directory.join(LOCKDOWN_FILE_NAME)
    }

    pub fn dns_recovery_file(&self) -> PathBuf {
        self.data_directory.join(DNS_RECOVERY_FILE_NAME)
    }

    pub async fn prepare_wireguard_config_file(
        &self,
        provider_name: &CloudProviderName,
        region: &str,
        instance_id: &str,
    ) -> Result<PathBuf> {
        let file_name = get_wireguard_config_file_name(*provider_name, region, instance_id);
        let directory = ensure_directory_exists(self.configs_directory()).await?;
        let path = directory.join(file_name);
        debug!("resolved WireGuard config file path: {}", path.display());
        Ok(path)
    }
}

pub fn locate_user_data_directory(namespace: &ResourceNamespace) -> Result<PathBuf> {
    let home_directory = dirs::home_dir().ok_or(ConfigurationError::HomeDirectoryNotAvailable)?;
    Ok(locate_data_directory(&home_directory, namespace))
}

pub fn locate_data_directory(home_directory: &Path, namespace: &ResourceNamespace) -> PathBuf {
    home_directory.join(format!(".{namespace}"))
}

fn get_wireguard_config_file_name(
    provider_name: CloudProviderName,
    region: &str,
    instance_id: &str,
) -> String {
    let safe_id = instance_id.replace('/', "_");
    format!("{provider_name}-{region}-{safe_id}.conf")
}

async fn ensure_directory_exists(directory: PathBuf) -> Result<PathBuf> {
    if !try_exists(&directory)
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "check",
            path: directory.clone(),
            source,
        })?
    {
        debug!("creating configs directory: {}", directory.display());
        create_dir_all(&directory)
            .await
            .map_err(|source| ConfigurationError::DataFile {
                operation: "create",
                path: directory.clone(),
                source,
            })?;
    }

    Ok(directory)
}

#[cfg(test)]
mod tests;
