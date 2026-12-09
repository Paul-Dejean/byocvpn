use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    path::Path,
};

use byocvpn_aws::{AwsCredentials, resolve_account_id_with_endpoints};
use byocvpn_azure::AzureCredentials;
use byocvpn_core::{
    cloud_provider::CloudProviderName,
    error::Result,
    storage::credentials::{CredentialStore, ProviderIdentity, StoredCredentials},
};
use byocvpn_gcp::GcpCredentials;
use byocvpn_oracle::OracleCredentials;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    cloud_endpoints::CloudEndpoints, stored_credentials_factory::ensure_cloud_relay_is_reachable,
};

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "provider", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProviderCredentials {
    Aws(AwsCredentials),
    Oracle(OracleCredentials),
    Gcp(GcpCredentials),
    Azure(AzureCredentials),
}

impl Debug for ProviderCredentials {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        write!(formatter, "ProviderCredentials({})", self.provider())
    }
}

impl ProviderCredentials {
    pub async fn load(data_directory: &Path, provider: CloudProviderName) -> Result<Self> {
        let store = CredentialStore::open_in(data_directory).await?;
        match provider {
            CloudProviderName::Aws => AwsCredentials::from_store(&store).map(Self::Aws),
            CloudProviderName::Oracle => OracleCredentials::from_store(&store).map(Self::Oracle),
            CloudProviderName::Gcp => GcpCredentials::from_store(&store).map(Self::Gcp),
            CloudProviderName::Azure => AzureCredentials::from_store(&store).map(Self::Azure),
        }
    }

    pub async fn save(
        &self,
        data_directory: &Path,
        endpoints: &CloudEndpoints,
    ) -> Result<ProviderIdentity> {
        let identity = self.resolve_identity(endpoints).await?;
        let mut store = CredentialStore::open_in(data_directory).await?;
        match self {
            Self::Aws(credentials) => credentials.write_to_store(&mut store),
            Self::Oracle(credentials) => credentials.write_to_store(&mut store),
            Self::Gcp(credentials) => credentials.write_to_store(&mut store),
            Self::Azure(credentials) => credentials.write_to_store(&mut store),
        }
        identity.write_to_store(&mut store, self.section());
        store.save()?;
        info!(provider = %self.provider(), account_id = %identity.account_id, "credentials saved");
        Ok(identity)
    }

    pub async fn load_identity(
        data_directory: &Path,
        provider: CloudProviderName,
    ) -> Result<Option<ProviderIdentity>> {
        let store = CredentialStore::open_in(data_directory).await?;
        Ok(ProviderIdentity::read_from_store(
            &store,
            get_credentials_section(provider),
        ))
    }

    pub async fn delete(data_directory: &Path, provider: CloudProviderName) -> Result<()> {
        let mut store = CredentialStore::open_in(data_directory).await?;
        store.delete_section(get_credentials_section(provider));
        store.save()
    }

    pub const fn provider(&self) -> CloudProviderName {
        match self {
            Self::Aws(_) => CloudProviderName::Aws,
            Self::Oracle(_) => CloudProviderName::Oracle,
            Self::Gcp(_) => CloudProviderName::Gcp,
            Self::Azure(_) => CloudProviderName::Azure,
        }
    }

    const fn section(&self) -> &'static str {
        get_credentials_section(self.provider())
    }

    async fn resolve_identity(&self, endpoints: &CloudEndpoints) -> Result<ProviderIdentity> {
        let account_id = match self {
            Self::Aws(credentials) => {
                ensure_cloud_relay_is_reachable().await?;
                resolve_account_id_with_endpoints(credentials, &endpoints.aws).await?
            }
            Self::Oracle(credentials) => credentials.tenancy_ocid.clone(),
            Self::Gcp(credentials) => credentials.project_id.clone(),
            Self::Azure(credentials) => credentials.subscription_id.clone(),
        };
        Ok(ProviderIdentity::new(account_id))
    }
}

const fn get_credentials_section(provider: CloudProviderName) -> &'static str {
    match provider {
        CloudProviderName::Aws => AwsCredentials::CREDENTIALS_SECTION,
        CloudProviderName::Oracle => OracleCredentials::CREDENTIALS_SECTION,
        CloudProviderName::Gcp => GcpCredentials::CREDENTIALS_SECTION,
        CloudProviderName::Azure => AzureCredentials::CREDENTIALS_SECTION,
    }
}
