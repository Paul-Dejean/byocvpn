use std::{path::PathBuf, time::Duration};

use async_trait::async_trait;
use byocvpn_aws::{AwsCredentials, AwsProvider};
use byocvpn_azure::{AzureCredentials, AzureProvider};
use byocvpn_core::{
    cloud_provider::{CloudProvider, CloudProviderName},
    daemon::cloud_relay::{get_relay_address, is_traffic_relayed},
    error::{DaemonError, Result},
    managed_resources::ResourceNamespace,
    provider_factory::ProviderFactory,
    storage::credentials::{CredentialStore, StoredCredentials},
};
use byocvpn_gcp::{GcpCredentials, GcpProvider};
use byocvpn_oracle::{OracleCredentials, OracleProvider};
use tokio::{net::TcpStream, time::timeout};
use tracing::debug;

use crate::cloud_endpoints::CloudEndpoints;

const RELAY_PROBE_TIMEOUT: Duration = Duration::from_secs(2);
const ALL_PROVIDERS: [CloudProviderName; 4] = [
    CloudProviderName::Aws,
    CloudProviderName::Azure,
    CloudProviderName::Gcp,
    CloudProviderName::Oracle,
];

#[derive(Debug, Clone)]
pub struct StoredCredentialsProviderFactory {
    data_directory: PathBuf,
    endpoints: CloudEndpoints,
    namespace: ResourceNamespace,
}

impl StoredCredentialsProviderFactory {
    pub fn new(data_directory: PathBuf) -> Self {
        Self::with_endpoints(data_directory, CloudEndpoints::default())
    }

    pub fn with_endpoints(data_directory: PathBuf, endpoints: CloudEndpoints) -> Self {
        Self {
            data_directory,
            endpoints,
            namespace: ResourceNamespace::default(),
        }
    }

    #[must_use]
    pub fn in_namespace(mut self, namespace: ResourceNamespace) -> Self {
        self.namespace = namespace;
        self
    }
}

#[async_trait]
impl ProviderFactory for StoredCredentialsProviderFactory {
    async fn list_configured(&self) -> Result<Vec<CloudProviderName>> {
        let store = CredentialStore::open_in(&self.data_directory).await?;
        Ok(ALL_PROVIDERS
            .into_iter()
            .filter(|provider| has_credentials(*provider, &store))
            .collect())
    }

    async fn create(&self, provider: CloudProviderName) -> Result<Box<dyn CloudProvider>> {
        debug!("creating {provider} cloud provider");
        if self.endpoints == CloudEndpoints::default() {
            ensure_cloud_relay_is_reachable().await?;
        }
        let store = CredentialStore::open_in(&self.data_directory).await?;
        let namespace = self.namespace.clone();
        let cloud_provider: Box<dyn CloudProvider> = match provider {
            CloudProviderName::Aws => Box::new(
                AwsProvider::with_endpoints(
                    AwsCredentials::from_store(&store)?,
                    self.endpoints.aws.clone(),
                )
                .in_namespace(namespace),
            ),
            CloudProviderName::Azure => Box::new(
                AzureProvider::with_client_secret(
                    AzureCredentials::from_store(&store)?,
                    self.endpoints.azure.clone(),
                )?
                .in_namespace(namespace),
            ),
            CloudProviderName::Gcp => Box::new(
                GcpProvider::connect_with_endpoints(
                    GcpCredentials::from_store(&store)?,
                    self.endpoints.gcp.clone(),
                )
                .await?
                .in_namespace(namespace),
            ),
            CloudProviderName::Oracle => Box::new(
                OracleProvider::with_endpoints(
                    OracleCredentials::from_store(&store)?,
                    self.endpoints.oracle.clone(),
                )
                .in_namespace(namespace),
            ),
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
