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
    account,
    auth::parse_credentials_from_service_account_json,
    client::GcpClient,
    credentials::GcpCredentials,
    endpoints::GcpEndpoints,
    image, instance, network, permissions, pricing, regions,
    steps::{self, GcpStepId, parse_step_id},
};

#[derive(Debug)]
pub struct GcpProvider {
    client: GcpClient,
}

impl GcpProvider {
    pub async fn connect(credentials: GcpCredentials) -> Result<Self> {
        Self::connect_with_endpoints(credentials, GcpEndpoints::default()).await
    }

    pub async fn connect_with_endpoints(
        credentials: GcpCredentials,
        endpoints: GcpEndpoints,
    ) -> Result<Self> {
        let (service_account_credentials, project_id) =
            parse_credentials_from_service_account_json(&credentials.service_account_json)?;
        let client = GcpClient::connect(service_account_credentials, project_id, endpoints).await?;
        Ok(Self { client })
    }

    #[must_use]
    pub fn in_namespace(mut self, namespace: ResourceNamespace) -> Self {
        self.client.namespace = namespace;
        self
    }
}

#[async_trait]
impl CloudProvider for GcpProvider {
    fn get_provider_name(&self) -> CloudProviderName {
        CloudProviderName::Gcp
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
        account::ensure_compute_api_enabled(&self.client).await?;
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
        let image_self_link = image::resolve_boot_image(&self.client).await?;
        Ok(
            instance::spawn_instance(&self.client, &region_network, &image_self_link, params)
                .await?,
        )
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
        Ok(pricing::fetch_pricing(&self.client, region, instance_type, capacity_mode).await?)
    }

    fn get_provision_account_steps(&self) -> Vec<JobStep> {
        steps::build_provision_account_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_provision_account_step(&self, step_id: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            GcpStepId::SetupApi => {
                account::ensure_compute_api_enabled(&self.client).await?;
                Ok(account::ensure_cloud_billing_api_enabled(&self.client).await?)
            }
            GcpStepId::SetupVpc => {
                network::ensure_vpc(&self.client).await?;
                Ok(())
            }
            GcpStepId::SetupFirewall => Ok(network::ensure_firewall_rules(&self.client).await?),
            GcpStepId::RegionSubnet
            | GcpStepId::SetupNetwork
            | GcpStepId::Launch
            | GcpStepId::WireguardReady => {
                Err(InternalError::unknown_step(CloudProviderName::Gcp, step_id).into())
            }
        }
    }

    fn get_enable_region_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_enable_region_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_enable_region_step(&self, step_id: &str, region: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            GcpStepId::RegionSubnet => {
                network::ensure_subnet(&self.client, region).await?;
                Ok(())
            }
            GcpStepId::SetupApi
            | GcpStepId::SetupVpc
            | GcpStepId::SetupFirewall
            | GcpStepId::SetupNetwork
            | GcpStepId::Launch
            | GcpStepId::WireguardReady => {
                Err(InternalError::unknown_step(CloudProviderName::Gcp, step_id).into())
            }
        }
    }

    fn get_spawn_steps(&self, _region: &str) -> Vec<JobStep> {
        steps::build_spawn_steps()
    }

    #[instrument(level = "debug", skip(self), err(level = "debug"))]
    async fn run_spawn_step(&self, step_id: &str, region: &str) -> Result<()> {
        match parse_step_id(step_id)? {
            GcpStepId::SetupNetwork => {
                account::ensure_account_network(&self.client).await?;
                network::ensure_region_network(&self.client, region).await?;
                Ok(())
            }
            GcpStepId::Launch | GcpStepId::WireguardReady => Ok(()),
            GcpStepId::SetupApi
            | GcpStepId::SetupVpc
            | GcpStepId::SetupFirewall
            | GcpStepId::RegionSubnet => {
                Err(InternalError::unknown_step(CloudProviderName::Gcp, step_id).into())
            }
        }
    }
}
