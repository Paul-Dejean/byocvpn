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
use futures::future::join_all;
use tracing::{debug, instrument, warn};

use crate::{
    client::AwsClient,
    credentials::AwsCredentials,
    endpoints::AwsEndpoints,
    image, instance, network, permissions, pricing, regions,
    steps::{self, AwsStepId, parse_step_id},
};

#[derive(Debug)]
pub struct AwsProvider {
    credentials: AwsCredentials,
    endpoints: AwsEndpoints,
    namespace: ResourceNamespace,
}

impl AwsProvider {
    pub fn new(credentials: AwsCredentials) -> Self {
        Self::with_endpoints(credentials, AwsEndpoints::default())
    }

    pub fn with_endpoints(credentials: AwsCredentials, endpoints: AwsEndpoints) -> Self {
        Self {
            credentials,
            endpoints,
            namespace: ResourceNamespace::default(),
        }
    }

    #[must_use]
    pub fn in_namespace(mut self, namespace: ResourceNamespace) -> Self {
        self.namespace = namespace;
        self
    }

    fn build_client(&self, region: Option<&str>) -> AwsClient {
        AwsClient::new(&self.credentials, region, &self.endpoints, &self.namespace)
    }

    async fn list_instances_in_all_regions(&self) -> Result<Vec<InstanceInfo>> {
        let regions = self.get_regions().await?;
        let outcomes = join_all(regions.iter().map(|region| async move {
            let client = self.build_client(Some(&region.name));
            match instance::list_instances(&client, &region.name).await {
                Ok(instances) => {
                    debug!(region = %region.name, count = instances.len(), "instances listed");
                    instances
                }
                Err(error) => {
                    warn!(region = %region.name, %error, "region skipped");
                    Vec::new()
                }
            }
        }))
        .await;
        Ok(outcomes.into_iter().flatten().collect())
    }
}

#[async_trait]
impl CloudProvider for AwsProvider {
    fn get_provider_name(&self) -> CloudProviderName {
        CloudProviderName::Aws
    }

    fn supports_spot(&self) -> bool {
        true
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn verify_permissions(&self) -> Result<Vec<PermissionStatus>> {
        let client = self.build_client(None);
        Ok(permissions::verify_permissions(&client).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn get_regions(&self) -> Result<Vec<Region>> {
        let client = self.build_client(None);
        Ok(regions::list_regions(&client).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn list_instances(&self, region: Option<&str>) -> Result<Vec<InstanceInfo>> {
        match region {
            Some(region_name) => {
                let client = self.build_client(Some(region_name));
                Ok(instance::list_instances(&client, region_name).await?)
            }
            None => self.list_instances_in_all_regions().await,
        }
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn spawn_instance(&self, params: &SpawnInstanceParams<'_>) -> Result<InstanceInfo> {
        let client = self.build_client(Some(params.region));
        let region_network = network::ensure_region_network(&client).await?;
        let image_id = image::resolve_boot_image(&client).await?;
        Ok(instance::spawn_instance(&client, &region_network, &image_id, params).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn terminate_instance(&self, params: &TerminateInstanceParams<'_>) -> Result<()> {
        let client = self.build_client(Some(params.region));
        Ok(instance::terminate_instance(&client, params.instance_id).await?)
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn fetch_pricing(
        &self,
        region: &str,
        instance_type: &str,
        capacity_mode: CapacityMode,
    ) -> Result<PricingInfo> {
        let client = self.build_client(Some(region));
        Ok(Box::pin(pricing::fetch_pricing(
            &client,
            region,
            instance_type,
            capacity_mode,
        ))
        .await?)
    }

    fn get_provision_account_steps(&self) -> Vec<JobStep> {
        steps::build_provision_account_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_provision_account_step(&self, step_id: &str) -> Result<()> {
        Err(InternalError::unknown_step(CloudProviderName::Aws, step_id).into())
    }

    fn get_enable_region_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_enable_region_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_enable_region_step(&self, step_id: &str, region: &str) -> Result<()> {
        let client = self.build_client(Some(region));
        match parse_step_id(step_id)? {
            AwsStepId::SetupVpc => {
                network::ensure_vpc(&client).await?;
            }
            AwsStepId::SetupIgw => {
                let vpc_id = network::ensure_vpc(&client).await?;
                network::ensure_internet_gateway(&client, &vpc_id).await?;
            }
            AwsStepId::RegionSubnets => {
                let vpc_id = network::ensure_vpc(&client).await?;
                network::ensure_subnet(&client, &vpc_id).await?;
            }
            AwsStepId::RegionSecurityGroup => {
                let vpc_id = network::ensure_vpc(&client).await?;
                network::ensure_security_group(&client, &vpc_id).await?;
            }
            AwsStepId::SetupNetwork | AwsStepId::Launch | AwsStepId::WireguardReady => {
                return Err(InternalError::unknown_step(CloudProviderName::Aws, step_id).into());
            }
        }
        Ok(())
    }

    fn get_spawn_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_spawn_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_spawn_step(&self, step_id: &str, region: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            AwsStepId::SetupNetwork => {
                let client = self.build_client(Some(region));
                network::ensure_region_network(&client).await?;
                Ok(())
            }
            AwsStepId::Launch | AwsStepId::WireguardReady => Ok(()),
            AwsStepId::SetupVpc
            | AwsStepId::SetupIgw
            | AwsStepId::RegionSubnets
            | AwsStepId::RegionSecurityGroup => {
                Err(InternalError::unknown_step(CloudProviderName::Aws, step_id).into())
            }
        }
    }
}
