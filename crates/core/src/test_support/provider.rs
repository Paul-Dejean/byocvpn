use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;
use thiserror::Error;

use crate::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, PermissionStatus,
        PricingInfo, Region, SpawnInstanceParams, TerminateInstanceParams,
    },
    error::{CloudError, CredentialsError, Error, ErrorKind, Result},
    jobs::JobStep,
    provider_factory::ProviderFactory,
    test_support::builders::{build_instance, build_pricing},
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProviderOperation {
    VerifyPermissions,
    SpawnInstance,
    SpawnSpotInstance,
    TerminateInstance,
    ListInstances,
    GetRegions,
    FetchPricing,
    Step(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnRequest {
    pub region: String,
    pub capacity_mode: CapacityMode,
}

#[derive(Debug, Error)]
#[error("{message}")]
pub struct TestCloudError {
    provider: CloudProviderName,
    message: String,
    kind: ErrorKind,
}

#[derive(Debug, Clone)]
struct ScriptedFailure {
    message: String,
    kind: ErrorKind,
}

#[derive(Debug, Clone)]
pub struct TestProvider {
    state: Arc<Mutex<TestProviderState>>,
}

#[derive(Debug)]
struct TestProviderState {
    name: CloudProviderName,
    supports_spot: bool,
    instances: Vec<InstanceInfo>,
    instance_to_launch: InstanceInfo,
    pricing: PricingInfo,
    spawn_steps: Vec<JobStep>,
    provision_account_steps: Vec<JobStep>,
    enable_region_steps: Vec<JobStep>,
    failures: BTreeMap<ProviderOperation, ScriptedFailure>,
    spawn_requests: Vec<SpawnRequest>,
    steps_run: Vec<String>,
    pricing_lookup_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TestProviderFactory {
    providers: Vec<TestProvider>,
}

impl TestProvider {
    #[must_use]
    pub fn new(name: CloudProviderName) -> Self {
        Self {
            state: Arc::new(Mutex::new(TestProviderState {
                name,
                supports_spot: false,
                instances: Vec::new(),
                instance_to_launch: InstanceInfo {
                    provider: name,
                    ..build_instance()
                },
                pricing: build_pricing(),
                spawn_steps: Vec::new(),
                provision_account_steps: Vec::new(),
                enable_region_steps: Vec::new(),
                failures: BTreeMap::new(),
                spawn_requests: Vec::new(),
                steps_run: Vec::new(),
                pricing_lookup_count: 0,
            })),
        }
    }

    #[must_use]
    pub fn with_instance(self, instance: InstanceInfo) -> Self {
        self.lock().instances.push(instance);
        self
    }

    #[must_use]
    pub fn launching(self, instance: InstanceInfo) -> Self {
        self.lock().instance_to_launch = instance;
        self
    }

    #[must_use]
    pub fn with_spot_support(self) -> Self {
        self.lock().supports_spot = true;
        self
    }

    #[must_use]
    pub fn with_pricing(self, pricing: PricingInfo) -> Self {
        self.lock().pricing = pricing;
        self
    }

    #[must_use]
    pub fn with_spawn_steps(self, step_ids: &[&str]) -> Self {
        self.lock().spawn_steps = build_steps(step_ids);
        self
    }

    #[must_use]
    pub fn with_provision_account_steps(self, step_ids: &[&str]) -> Self {
        self.lock().provision_account_steps = build_steps(step_ids);
        self
    }

    #[must_use]
    pub fn with_enable_region_steps(self, step_ids: &[&str]) -> Self {
        self.lock().enable_region_steps = build_steps(step_ids);
        self
    }

    #[must_use]
    pub fn failing(self, operation: ProviderOperation, message: &str) -> Self {
        self.start_failing(operation, message);
        self
    }

    #[must_use]
    pub fn failing_as_not_found(self, operation: ProviderOperation, message: &str) -> Self {
        self.lock().failures.insert(
            operation,
            ScriptedFailure {
                message: message.to_string(),
                kind: ErrorKind::NotFound,
            },
        );
        self
    }

    pub fn start_failing(&self, operation: ProviderOperation, message: &str) {
        self.lock().failures.insert(
            operation,
            ScriptedFailure {
                message: message.to_string(),
                kind: ErrorKind::Cloud,
            },
        );
    }

    pub fn instances(&self) -> Vec<InstanceInfo> {
        self.lock().instances.clone()
    }

    pub fn spawn_requests(&self) -> Vec<SpawnRequest> {
        self.lock().spawn_requests.clone()
    }

    pub fn steps_run(&self) -> Vec<String> {
        self.lock().steps_run.clone()
    }

    pub fn pricing_lookup_count(&self) -> u32 {
        self.lock().pricing_lookup_count
    }

    fn lock(&self) -> MutexGuard<'_, TestProviderState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn fail_if_scripted(&self, operation: &ProviderOperation) -> Result<()> {
        let state = self.lock();
        state.failures.get(operation).map_or(Ok(()), |failure| {
            Err(Error::Cloud(Box::new(TestCloudError {
                provider: state.name,
                message: failure.message.clone(),
                kind: failure.kind,
            })))
        })
    }

    fn run_step(&self, step_id: &str) -> Result<()> {
        self.fail_if_scripted(&ProviderOperation::Step(step_id.to_string()))?;
        self.lock().steps_run.push(step_id.to_string());
        Ok(())
    }
}

impl TestProviderFactory {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_provider(mut self, provider: &TestProvider) -> Self {
        self.providers.push(provider.clone());
        self
    }
}

impl CloudError for TestCloudError {
    fn provider(&self) -> CloudProviderName {
        self.provider
    }

    fn kind(&self) -> ErrorKind {
        self.kind
    }
}

#[async_trait]
impl CloudProvider for TestProvider {
    async fn verify_permissions(&self) -> Result<Vec<PermissionStatus>> {
        self.fail_if_scripted(&ProviderOperation::VerifyPermissions)?;
        Ok(Vec::new())
    }

    async fn spawn_instance(&self, params: &SpawnInstanceParams<'_>) -> Result<InstanceInfo> {
        self.lock().spawn_requests.push(SpawnRequest {
            region: params.region.to_string(),
            capacity_mode: params.capacity_mode,
        });
        self.fail_if_scripted(&match params.capacity_mode {
            CapacityMode::Spot => ProviderOperation::SpawnSpotInstance,
            CapacityMode::OnDemand => ProviderOperation::SpawnInstance,
        })?;
        let mut state = self.lock();
        let instance = InstanceInfo {
            region: params.region.to_string(),
            spawn_id: Some(params.spawn_id.to_string()),
            capacity_mode: params.capacity_mode,
            ..state.instance_to_launch.clone()
        };
        state.instances.push(instance.clone());
        drop(state);
        Ok(instance)
    }

    async fn terminate_instance(&self, params: &TerminateInstanceParams<'_>) -> Result<()> {
        self.fail_if_scripted(&ProviderOperation::TerminateInstance)?;
        self.lock()
            .instances
            .retain(|instance| instance.id != params.instance_id);
        Ok(())
    }

    async fn list_instances(&self, region: Option<&str>) -> Result<Vec<InstanceInfo>> {
        self.fail_if_scripted(&ProviderOperation::ListInstances)?;
        Ok(self
            .lock()
            .instances
            .iter()
            .filter(|instance| region.is_none_or(|region| instance.region == region))
            .cloned()
            .collect())
    }

    async fn get_regions(&self) -> Result<Vec<Region>> {
        self.fail_if_scripted(&ProviderOperation::GetRegions)?;
        Ok(Vec::new())
    }

    async fn fetch_pricing(
        &self,
        _region: &str,
        _instance_type: &str,
        _capacity_mode: CapacityMode,
    ) -> Result<PricingInfo> {
        self.lock().pricing_lookup_count += 1;
        self.fail_if_scripted(&ProviderOperation::FetchPricing)?;
        Ok(self.lock().pricing)
    }

    fn get_provider_name(&self) -> CloudProviderName {
        self.lock().name
    }

    fn supports_spot(&self) -> bool {
        self.lock().supports_spot
    }

    fn get_spawn_steps(&self, _region: &str) -> Vec<JobStep> {
        self.lock().spawn_steps.clone()
    }

    async fn run_spawn_step(&self, step_id: &str, _region: &str) -> Result<()> {
        self.run_step(step_id)
    }

    fn get_provision_account_steps(&self) -> Vec<JobStep> {
        self.lock().provision_account_steps.clone()
    }

    async fn run_provision_account_step(&self, step_id: &str) -> Result<()> {
        self.run_step(step_id)
    }

    fn get_enable_region_steps(&self, _region: &str) -> Vec<JobStep> {
        self.lock().enable_region_steps.clone()
    }

    async fn run_enable_region_step(&self, step_id: &str, _region: &str) -> Result<()> {
        self.run_step(step_id)
    }
}

#[async_trait]
impl ProviderFactory for TestProviderFactory {
    async fn list_configured(&self) -> Result<Vec<CloudProviderName>> {
        Ok(self
            .providers
            .iter()
            .map(CloudProvider::get_provider_name)
            .collect::<BTreeSet<CloudProviderName>>()
            .into_iter()
            .collect())
    }

    async fn create(&self, provider: CloudProviderName) -> Result<Box<dyn CloudProvider>> {
        let configured = self
            .providers
            .iter()
            .find(|configured| configured.get_provider_name() == provider)
            .ok_or(CredentialsError::NoProviderConfigured)?;
        Ok(Box::new(configured.clone()))
    }
}

fn build_steps(step_ids: &[&str]) -> Vec<JobStep> {
    step_ids
        .iter()
        .map(|step_id| JobStep::new(step_id, step_id))
        .collect()
}
