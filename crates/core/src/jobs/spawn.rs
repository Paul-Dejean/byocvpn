use std::path::Path;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::{Instrument, debug, info, info_span, warn};

use crate::{
    app_context::AppContext,
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
        SpawnInstanceParams,
    },
    error::{Error, ErrorPayload, InstanceError, Result},
    instances::{
        connectivity::{ReadinessProbe, wait_until_ready},
        pricing::resolve_instance_pricing,
    },
    jobs::{
        JobObserver, JobStep, JobStepStatus, JobSteps, build_job_id,
        enable_region::EnableRegionObserver,
        provision_account::ProvisionAccountObserver,
        region_preparation::ensure_region_ready,
        registry::{SpawnJobRegistry, SpawnJobState},
        run_job_steps,
    },
    key_pair::{KeyPair, generate_key_pair},
    storage::ledger::LedgerEntry,
    wireguard_config::write_client_config,
};

const LAUNCH_STEP_ID: &str = "launch";
const WIREGUARD_READY_STEP_ID: &str = "wireguard_ready";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SpawnJob {
    pub job_id: String,
    pub steps: Vec<JobStep>,
    pub region: String,
    pub provider: CloudProviderName,
    pub capacity_mode: CapacityMode,
}

pub trait SpawnJobObserver: JobObserver {
    fn on_job_started(&self, job: &SpawnJobState);
    fn on_instance_launched(&self, instance: &InstanceInfo);
    fn on_job_completed(&self, instance: &InstanceInfo);
    fn on_job_failed(&self, error: &Error);
}

struct SpawnSteps<'a> {
    provider: &'a dyn CloudProvider,
    context: &'a AppContext,
    job: &'a SpawnJob,
    keys: SpawnKeys,
    launched_instance: Option<InstanceInfo>,
    observer: &'a dyn SpawnJobObserver,
}

struct RegistryTrackingObserver<'a> {
    registry: &'a SpawnJobRegistry,
    job_id: &'a str,
    observer: &'a dyn SpawnJobObserver,
}

struct SpawnKeys {
    client: KeyPair,
    server: KeyPair,
}

impl SpawnKeys {
    fn generate() -> Self {
        Self {
            client: generate_key_pair(),
            server: generate_key_pair(),
        }
    }
}

#[async_trait]
impl JobSteps for SpawnSteps<'_> {
    async fn run_step(&mut self, step: &JobStep) -> Result<()> {
        match step.id.as_str() {
            LAUNCH_STEP_ID => {
                let instance = launch_instance(
                    self.provider,
                    &self.context.data_directory,
                    self.job,
                    &self.keys,
                )
                .await?;
                self.context
                    .spawn_jobs
                    .set_instance_id(&self.job.job_id, instance.id.clone());
                let pricing = match resolve_instance_pricing(
                    self.context,
                    instance.provider,
                    &instance.region,
                    &instance.instance_type,
                    instance.capacity_mode,
                )
                .await
                {
                    Ok(pricing) => Some(pricing),
                    Err(error) => {
                        warn!(instance_id = %instance.id, error = %error.describe(), "pricing not recorded");
                        None
                    }
                };
                self.context
                    .ledger
                    .insert_entry(LedgerEntry::build_for_launched_instance(&instance, pricing));
                self.launched_instance = Some(instance);
                Ok(())
            }
            WIREGUARD_READY_STEP_ID => {
                wait_until_wireguard_ready(
                    self.context.readiness_probe.as_ref(),
                    self.launched_instance.as_ref(),
                )
                .await
            }
            step_id => {
                self.provider
                    .run_spawn_step(step_id, &self.job.region)
                    .await
            }
        }
    }

    fn on_step_completed(&mut self, step: &JobStep) {
        if step.id == LAUNCH_STEP_ID
            && let Some(instance) = &self.launched_instance
        {
            self.observer.on_instance_launched(instance);
        }
    }
}

impl JobObserver for RegistryTrackingObserver<'_> {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, error: Option<ErrorPayload>) {
        self.registry
            .update_step_status(self.job_id, &step.id, status, error.clone());
        self.observer.on_step_changed(step, status, error);
    }
}

pub async fn prepare_region_and_spawn<Observer>(
    provider: &dyn CloudProvider,
    context: &AppContext,
    region: &str,
    capacity_mode: CapacityMode,
    observer: &Observer,
) -> Result<InstanceInfo>
where
    Observer: ProvisionAccountObserver + EnableRegionObserver + SpawnJobObserver,
{
    ensure_region_ready(provider, context, region, observer).await?;
    run_spawn_job(provider, context, region, capacity_mode, observer).await
}

pub async fn run_spawn_job(
    provider: &dyn CloudProvider,
    context: &AppContext,
    region: &str,
    capacity_mode: CapacityMode,
    observer: &dyn SpawnJobObserver,
) -> Result<InstanceInfo> {
    let provider_name = provider.get_provider_name();
    let job = SpawnJob {
        job_id: build_job_id(&provider_name, None),
        steps: provider.get_spawn_steps(region),
        region: region.to_string(),
        provider: provider_name,
        capacity_mode,
    };
    let span = info_span!("spawn_job", job_id = %job.job_id, provider = %provider_name, %region, %capacity_mode);
    async move {
        let job_state = context.spawn_jobs.register(job.clone());
        observer.on_job_started(&job_state);
        info!(steps = job.steps.len(), "spawn job started");

        let mut spawn_steps = SpawnSteps {
            provider,
            context,
            job: &job,
            keys: SpawnKeys::generate(),
            launched_instance: None,
            observer,
        };
        let tracking_observer = RegistryTrackingObserver {
            registry: &context.spawn_jobs,
            job_id: &job.job_id,
            observer,
        };

        let outcome = run_job_steps(&job.steps, &mut spawn_steps, &tracking_observer).await;
        let outcome = outcome.and_then(|()| {
            spawn_steps.launched_instance.ok_or_else(|| {
                InstanceError::LaunchStepMissing {
                    step: "completion".to_string(),
                }
                .into()
            })
        });

        match outcome {
            Ok(mut instance) => {
                context.spawn_jobs.deregister(&job.job_id);
                context.ledger.mark_setup_complete(&instance.id);
                instance.state = InstanceState::Running;
                info!(instance_id = %instance.id, "spawn job completed");
                observer.on_job_completed(&instance);
                Ok(instance)
            }
            Err(error) => {
                context
                    .spawn_jobs
                    .mark_failed(&job.job_id, error.to_payload());
                warn!(error = %error.describe(), "spawn job failed");
                observer.on_job_failed(&error);
                Err(error)
            }
        }
    }
    .instrument(span)
    .await
}

async fn launch_instance(
    provider: &dyn CloudProvider,
    data_directory: &Path,
    job: &SpawnJob,
    keys: &SpawnKeys,
) -> Result<InstanceInfo> {
    let mut instance = spawn_preferring_requested_capacity(provider, job, keys).await?;
    debug!(instance_id = %instance.id, capacity_mode = %instance.capacity_mode, "instance launched");

    write_client_config(
        data_directory,
        &job.provider,
        &job.region,
        &instance,
        &keys.client.private_key,
        &keys.server.public_key,
    )
    .await?;

    instance.state = InstanceState::Installing;
    Ok(instance)
}

async fn spawn_preferring_requested_capacity(
    provider: &dyn CloudProvider,
    job: &SpawnJob,
    keys: &SpawnKeys,
) -> Result<InstanceInfo> {
    let capacity_mode = resolve_capacity_mode(job.capacity_mode, provider.supports_spot());
    let first_attempt = provider
        .spawn_instance(&build_spawn_params(job, keys, capacity_mode))
        .await;
    match first_attempt {
        Err(error) if capacity_mode == CapacityMode::Spot => {
            warn!(error = %error.describe(), "spot server not launched, launching a regular server");
            provider
                .spawn_instance(&build_spawn_params(job, keys, CapacityMode::OnDemand))
                .await
        }
        launched_or_failed => launched_or_failed,
    }
}

const fn resolve_capacity_mode(requested: CapacityMode, supports_spot: bool) -> CapacityMode {
    match requested {
        CapacityMode::Spot if supports_spot => CapacityMode::Spot,
        CapacityMode::Spot | CapacityMode::OnDemand => CapacityMode::OnDemand,
    }
}

fn build_spawn_params<'a>(
    job: &'a SpawnJob,
    keys: &'a SpawnKeys,
    capacity_mode: CapacityMode,
) -> SpawnInstanceParams<'a> {
    SpawnInstanceParams {
        region: &job.region,
        server_private_key: &keys.server.private_key,
        client_public_key: &keys.client.public_key,
        spawn_id: &job.job_id,
        capacity_mode,
    }
}

async fn wait_until_wireguard_ready(
    readiness_probe: &dyn ReadinessProbe,
    launched_instance: Option<&InstanceInfo>,
) -> Result<()> {
    let instance = launched_instance.ok_or_else(|| InstanceError::LaunchStepMissing {
        step: WIREGUARD_READY_STEP_ID.to_string(),
    })?;
    wait_until_ready(readiness_probe, &instance.public_ip_v4).await
}

#[cfg(test)]
mod tests;
