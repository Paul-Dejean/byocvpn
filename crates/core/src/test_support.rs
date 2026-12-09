use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use async_trait::async_trait;
use jiff::Timestamp;
use serde_json::{Value, to_value};
use thiserror::Error;

use crate::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
        PermissionStatus, PricingInfo, Region, SpawnInstanceParams, TerminateInstanceParams,
    },
    daemon::client::{DaemonClient, DaemonCommand},
    error::{CloudError, CredentialsError, DaemonError, Error, ErrorKind, ErrorPayload, Result},
    instances::{
        connectivity::{ProbeStatus, ReadinessProbe},
        monitor::InstanceMonitorObserver,
    },
    jobs::{
        JobObserver, JobStep, JobStepStatus, enable_region::EnableRegionObserver,
        provision_account::ProvisionAccountObserver, registry::SpawnJobState,
        spawn::SpawnJobObserver,
    },
    provider_factory::ProviderFactory,
    storage::ledger::LedgerEntry,
    tunnel::{ConnectedInstance, TunnelState, VpnStatus},
};

const LAUNCH_TIME: Timestamp = Timestamp::constant(1_767_225_600, 0);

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

#[derive(Debug, Clone)]
pub struct TestDaemonClient {
    state: Arc<Mutex<TestDaemonState>>,
}

#[derive(Debug)]
struct TestDaemonState {
    is_running: bool,
    status: VpnStatus,
    is_lockdown_enabled: bool,
    rejection: Option<String>,
    commands_received: Vec<DaemonCommand>,
}

#[derive(Debug, Clone, Default)]
pub struct TestReadinessProbe {
    statuses: BTreeMap<String, ProbeStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservedEvent {
    JobStarted,
    StepChanged {
        step_id: String,
        status: JobStepStatus,
    },
    InstanceLaunched {
        instance_id: String,
    },
    JobCompleted,
    JobFailed {
        message: String,
    },
    LongRunning {
        instance_id: String,
        running_for: Duration,
    },
    AutoTerminated {
        instance_id: String,
        notifications_enabled: bool,
    },
}

#[derive(Debug, Default)]
pub struct RecordingObserver {
    events: Mutex<Vec<ObservedEvent>>,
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

impl TestDaemonClient {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(TestDaemonState {
                is_running: true,
                status: VpnStatus::disconnected(),
                is_lockdown_enabled: false,
                rejection: None,
                commands_received: Vec::new(),
            })),
        }
    }

    #[must_use]
    pub fn stopped(self) -> Self {
        self.lock().is_running = false;
        self
    }

    #[must_use]
    pub fn connected_to(self, instance: ConnectedInstance) -> Self {
        self.lock().status = build_connected_status(instance);
        self
    }

    #[must_use]
    pub fn with_status(self, status: VpnStatus) -> Self {
        self.lock().status = status;
        self
    }

    #[must_use]
    pub fn with_lockdown_enabled(self) -> Self {
        self.lock().is_lockdown_enabled = true;
        self
    }

    #[must_use]
    pub fn rejecting_commands(self, message: &str) -> Self {
        self.lock().rejection = Some(message.to_string());
        self
    }

    pub fn commands_received(&self) -> Vec<DaemonCommand> {
        self.lock().commands_received.clone()
    }

    pub fn status(&self) -> VpnStatus {
        self.lock().status.clone()
    }

    pub fn is_lockdown_enabled(&self) -> bool {
        self.lock().is_lockdown_enabled
    }

    fn lock(&self) -> MutexGuard<'_, TestDaemonState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl TestReadinessProbe {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_status(mut self, ip_address: &str, status: ProbeStatus) -> Self {
        self.statuses.insert(ip_address.to_string(), status);
        self
    }
}

impl RecordingObserver {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn events(&self) -> Vec<ObservedEvent> {
        self.lock().clone()
    }

    fn record(&self, event: ObservedEvent) {
        self.lock().push(event);
    }

    fn lock(&self) -> MutexGuard<'_, Vec<ObservedEvent>> {
        self.events.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for TestDaemonClient {
    fn default() -> Self {
        Self::new()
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

#[async_trait]
impl DaemonClient for TestDaemonClient {
    async fn send_command(&self, command: DaemonCommand) -> Result<Value> {
        let mut state = self.lock();
        if !state.is_running {
            return Err(DaemonError::NotRunning.into());
        }
        state.commands_received.push(command.clone());
        if let Some(message) = &state.rejection {
            return Err(Error::Remote(ErrorPayload {
                kind: ErrorKind::Daemon,
                message: message.clone(),
                detail: None,
                operation: None,
                code: None,
            }));
        }
        match command {
            DaemonCommand::Connect(params) => {
                state.status = build_connected_status(ConnectedInstance {
                    instance_id: params.instance_id,
                    public_ip_v4: params.public_ip_v4,
                    public_ip_v6: params.public_ip_v6,
                    region: params.region,
                    provider: params.provider,
                });
                Ok(Value::Null)
            }
            DaemonCommand::Disconnect => {
                state.status = VpnStatus::disconnected();
                Ok(Value::Null)
            }
            DaemonCommand::Status => Ok(to_value(&state.status)?),
            DaemonCommand::SetLockdown { enabled } => {
                state.is_lockdown_enabled = enabled;
                Ok(Value::Null)
            }
            DaemonCommand::GetLockdown => Ok(Value::Bool(state.is_lockdown_enabled)),
            DaemonCommand::Stats | DaemonCommand::HealthCheck => Ok(Value::Null),
        }
    }

    async fn is_daemon_running(&self) -> bool {
        self.lock().is_running
    }
}

#[async_trait]
impl ReadinessProbe for TestReadinessProbe {
    async fn probe_status(&self, ip_address: &str) -> ProbeStatus {
        self.statuses
            .get(ip_address)
            .cloned()
            .unwrap_or(ProbeStatus::Ready)
    }
}

impl JobObserver for RecordingObserver {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, _error: Option<ErrorPayload>) {
        self.record(ObservedEvent::StepChanged {
            step_id: step.id.clone(),
            status,
        });
    }
}

impl SpawnJobObserver for RecordingObserver {
    fn on_job_started(&self, _job: &SpawnJobState) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_instance_launched(&self, instance: &InstanceInfo) {
        self.record(ObservedEvent::InstanceLaunched {
            instance_id: instance.id.clone(),
        });
    }

    fn on_job_completed(&self, _instance: &InstanceInfo) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl ProvisionAccountObserver for RecordingObserver {
    fn on_job_started(&self, _job_id: &str, _steps: &[JobStep]) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_job_completed(&self, _provider: &CloudProviderName) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl EnableRegionObserver for RecordingObserver {
    fn on_job_started(&self, _job_id: &str, _steps: &[JobStep]) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_job_completed(&self, _region: &str) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl InstanceMonitorObserver for RecordingObserver {
    fn on_long_running(&self, entry: &LedgerEntry, running_for: Duration) {
        self.record(ObservedEvent::LongRunning {
            instance_id: entry.instance_id.clone(),
            running_for,
        });
    }

    fn on_auto_terminated(&self, entry: &LedgerEntry, notifications_enabled: bool) {
        self.record(ObservedEvent::AutoTerminated {
            instance_id: entry.instance_id.clone(),
            notifications_enabled,
        });
    }
}

#[must_use]
pub fn build_instance() -> InstanceInfo {
    InstanceInfo {
        id: "i-0123456789abcdef0".to_string(),
        name: None,
        region: "eu-west-3".to_string(),
        state: InstanceState::Running,
        error_reason: None,
        public_ip_v4: "203.0.113.10".to_string(),
        public_ip_v6: "2001:db8::10".to_string(),
        provider: CloudProviderName::Aws,
        instance_type: "t3.micro".to_string(),
        launched_at: Some(LAUNCH_TIME),
        spawn_id: None,
        capacity_mode: CapacityMode::OnDemand,
    }
}

#[must_use]
pub fn build_ledger_entry() -> LedgerEntry {
    LedgerEntry {
        instance_id: "i-0123456789abcdef0".to_string(),
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        instance_type: "t3.micro".to_string(),
        capacity_mode: CapacityMode::OnDemand,
        launched_at: LAUNCH_TIME,
        terminated_at: None,
        idle_since: None,
        setup_complete: true,
        bytes_sent: 0,
        bytes_received: 0,
        pricing: None,
    }
}

#[must_use]
pub const fn build_pricing() -> PricingInfo {
    PricingInfo {
        hourly_rate: 0.0118,
        ip_hourly_rate: 0.005,
        egress_rate_per_gb: 0.09,
        storage_gb: 8.0,
        storage_rate_per_gb_month: 0.08,
    }
}

#[must_use]
pub fn build_connected_instance() -> ConnectedInstance {
    ConnectedInstance {
        instance_id: "i-0123456789abcdef0".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
    }
}

fn build_connected_status(instance: ConnectedInstance) -> VpnStatus {
    VpnStatus {
        state: TunnelState::Connected,
        instance: Some(instance),
        ..VpnStatus::disconnected()
    }
}

fn build_steps(step_ids: &[&str]) -> Vec<JobStep> {
    step_ids
        .iter()
        .map(|step_id| JobStep::new(step_id, step_id))
        .collect()
}
