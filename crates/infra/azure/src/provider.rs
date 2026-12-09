use std::sync::Arc;

use async_trait::async_trait;
use byocvpn_core::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, PermissionStatus,
        PricingInfo, Region, SpawnInstanceParams, TerminateInstanceParams,
    },
    error::{InternalError, Result},
    jobs::JobStep,
    managed_resources::ResourceNamespace,
};
use tracing::instrument;

use crate::{
    auth::{AccessTokenSource, ClientSecretTokenSource},
    client::AzureClient,
    credentials::AzureCredentials,
    endpoints::AzureEndpoints,
    instance, network, permissions, pricing, regions,
    steps::{self, AzureStepId, parse_step_id},
};

#[derive(Debug)]
pub struct AzureProvider {
    client: AzureClient,
}

impl AzureProvider {
    pub fn new(credentials: AzureCredentials) -> Result<Self> {
        Self::with_client_secret(credentials, AzureEndpoints::default())
    }

    pub fn with_client_secret(
        credentials: AzureCredentials,
        endpoints: AzureEndpoints,
    ) -> Result<Self> {
        let token_source = ClientSecretTokenSource::new(
            &credentials.tenant_id,
            &credentials.application_id,
            &credentials.secret_value,
        )?;
        Self::with_endpoints(
            credentials.subscription_id,
            Arc::new(token_source),
            endpoints,
        )
    }

    pub fn with_endpoints(
        subscription_id: String,
        token_source: Arc<dyn AccessTokenSource>,
        endpoints: AzureEndpoints,
    ) -> Result<Self> {
        let client = AzureClient::new(token_source, subscription_id, endpoints)?;
        Ok(Self { client })
    }

    #[must_use]
    pub fn in_namespace(self, namespace: ResourceNamespace) -> Self {
        Self {
            client: self.client.in_namespace(namespace),
        }
    }
}

#[async_trait]
impl CloudProvider for AzureProvider {
    fn get_provider_name(&self) -> CloudProviderName {
        CloudProviderName::Azure
    }

    fn supports_spot(&self) -> bool {
        true
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn verify_permissions(&self) -> Result<Vec<PermissionStatus>> {
        Ok(permissions::verify_permissions(&self.client).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn get_regions(&self) -> Result<Vec<Region>> {
        Ok(regions::list_regions(&self.client).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn list_instances(&self, region: Option<&str>) -> Result<Vec<InstanceInfo>> {
        match region {
            Some(region_name) => Ok(instance::list_instances(&self.client, region_name).await?),
            None => Ok(instance::list_all_instances(&self.client).await?),
        }
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn spawn_instance(&self, params: &SpawnInstanceParams<'_>) -> Result<InstanceInfo> {
        let region_network = network::ensure_region_network(&self.client, params.region).await?;
        Ok(instance::spawn_instance(&self.client, &region_network, params).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn terminate_instance(&self, params: &TerminateInstanceParams<'_>) -> Result<()> {
        Ok(instance::terminate_instance(&self.client, params.instance_id).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn fetch_pricing(
        &self,
        region: &str,
        instance_type: &str,
        capacity_mode: CapacityMode,
    ) -> Result<PricingInfo> {
        Ok(pricing::fetch_pricing(
            self.client.get_retail_prices_url(),
            region,
            instance_type,
            capacity_mode,
        )
        .await?)
    }

    fn get_provision_account_steps(&self) -> Vec<JobStep> {
        steps::build_provision_account_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_provision_account_step(&self, step_id: &str) -> Result<()> {
        Err(InternalError::unknown_step(CloudProviderName::Azure, step_id).into())
    }

    fn get_enable_region_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_enable_region_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_enable_region_step(&self, step_id: &str, region: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            AzureStepId::RegionResourceGroup => {
                network::ensure_resource_group(&self.client, region).await?;
                Ok(())
            }
            AzureStepId::RegionVnet => {
                network::ensure_virtual_network_resources(&self.client, region).await?;
                Ok(())
            }
            AzureStepId::SetupNetwork | AzureStepId::Launch | AzureStepId::WireguardReady => {
                Err(InternalError::unknown_step(CloudProviderName::Azure, step_id).into())
            }
        }
    }

    fn get_spawn_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_spawn_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_spawn_step(&self, step_id: &str, region: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            AzureStepId::SetupNetwork => {
                network::ensure_region_network(&self.client, region).await?;
                Ok(())
            }
            AzureStepId::Launch | AzureStepId::WireguardReady => Ok(()),
            AzureStepId::RegionResourceGroup | AzureStepId::RegionVnet => {
                Err(InternalError::unknown_step(CloudProviderName::Azure, step_id).into())
            }
        }
    }
}
