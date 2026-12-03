use std::time::Duration;

use async_trait::async_trait;
use byocvpn_aws::{AwsCredentials, AwsProvider};
use byocvpn_azure::{AzureCredentials, AzureProvider};
use byocvpn_core::{
    cloud_provider::{CloudProvider, CloudProviderName},
    cloud_relay::{get_relay_address, is_traffic_relayed},
    credentials::{CredentialStore, StoredCredentials},
    error::{DaemonError, Result},
    provider_factory::ProviderFactory,
};
use byocvpn_gcp::{GcpCredentials, GcpProvider};
use byocvpn_oracle::{OracleCredentials, OracleProvider};
use tokio::{net::TcpStream, time::timeout};
use tracing::debug;

const RELAY_PROBE_TIMEOUT: Duration = Duration::from_secs(2);
const ALL_PROVIDERS: [CloudProviderName; 4] = [
    CloudProviderName::Aws,
    CloudProviderName::Azure,
    CloudProviderName::Gcp,
    CloudProviderName::Oracle,
];

#[derive(Debug, Clone, Copy)]
pub struct StoredCredentialsProviderFactory;

#[async_trait]
impl ProviderFactory for StoredCredentialsProviderFactory {
    async fn list_configured(&self) -> Result<Vec<CloudProviderName>> {
        let store = CredentialStore::load().await?;
        Ok(ALL_PROVIDERS
            .into_iter()
            .filter(|provider| has_credentials(*provider, &store))
            .collect())
    }

    async fn create(&self, provider: CloudProviderName) -> Result<Box<dyn CloudProvider>> {
        debug!("creating {provider} cloud provider");
        ensure_cloud_relay_is_reachable().await?;
        let store = CredentialStore::load().await?;
        let cloud_provider: Box<dyn CloudProvider> = match provider {
            CloudProviderName::Aws => {
                Box::new(AwsProvider::new(AwsCredentials::from_store(&store)?))
            }
            CloudProviderName::Azure => {
                Box::new(AzureProvider::new(AzureCredentials::from_store(&store)?)?)
            }
            CloudProviderName::Gcp => {
                Box::new(GcpProvider::connect(GcpCredentials::from_store(&store)?).await?)
            }
            CloudProviderName::Oracle => {
                Box::new(OracleProvider::new(OracleCredentials::from_store(&store)?))
            }
        };
        Ok(cloud_provider)
    }
}

pub(crate) async fn ensure_cloud_relay_is_reachable() -> Result<()> {
    if !is_traffic_relayed() {
        return Ok(());
    }

    match timeout(RELAY_PROBE_TIMEOUT, TcpStream::connect(get_relay_address())).await {
        Ok(Ok(_relay_connection)) => Ok(()),
        Ok(Err(_)) | Err(_) => Err(DaemonError::NotRunning.into()),
    }
}

fn has_credentials(provider: CloudProviderName, store: &CredentialStore) -> bool {
    match provider {
        CloudProviderName::Aws => AwsCredentials::from_store(store).is_ok(),
        CloudProviderName::Azure => AzureCredentials::from_store(store).is_ok(),
        CloudProviderName::Gcp => GcpCredentials::from_store(store).is_ok(),
        CloudProviderName::Oracle => OracleCredentials::from_store(store).is_ok(),
    }
}
