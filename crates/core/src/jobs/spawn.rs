#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use async_trait::async_trait;
use tokio::{fs, io::AsyncWriteExt};
use tracing::{Instrument, debug, info, info_span, warn};

use crate::{
    app_context::AppContext,
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState, JobStep,
        JobStepStatus, SpawnInstanceParams, SpawnJob,
    },
    config::{generate_client_config, get_wireguard_config_file_path},
    connectivity,
    crypto::generate_keypair,
    error::{ConfigurationError, Error, ErrorPayload, InstanceError, Result},
    job_registry::{SpawnJobRegistry, SpawnJobState},
    jobs::{JobObserver, JobSteps, build_job_id, run_job_steps},
    ledger::LedgerEntry,
    pricing::resolve_instance_pricing,
};

const LAUNCH_STEP_ID: &str = "launch";
const WIREGUARD_READY_STEP_ID: &str = "wireguard_ready";

pub trait SpawnJobObserver: JobObserver {
    fn on_job_started(&self, job: &SpawnJobState);
    fn on_instance_launched(&self, instance: &InstanceInfo);
    fn on_job_completed(&self, instance: &InstanceInfo);
    fn on_job_failed(&self, error: &Error);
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

struct SpawnSteps<'a> {
    provider: &'a dyn CloudProvider,
    context: &'a AppContext,
    job: &'a SpawnJob,
    keys: SpawnKeys,
    launched_instance: Option<InstanceInfo>,
    observer: &'a dyn SpawnJobObserver,
}

#[async_trait]
impl JobSteps for SpawnSteps<'_> {
    async fn run_step(&mut self, step: &JobStep) -> Result<()> {
        match step.id.as_str() {
            LAUNCH_STEP_ID => {
                let instance = launch_instance(self.provider, self.job, &self.keys).await?;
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
                wait_until_wireguard_ready(self.launched_instance.as_ref()).await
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

struct RegistryTrackingObserver<'a> {
    registry: &'a SpawnJobRegistry,
    job_id: &'a str,
    observer: &'a dyn SpawnJobObserver,
}

impl JobObserver for RegistryTrackingObserver<'_> {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, error: Option<ErrorPayload>) {
        self.registry
            .update_step_status(self.job_id, &step.id, status, error.clone());
        self.observer.on_step_changed(step, status, error);
    }
}

async fn launch_instance(
    provider: &dyn CloudProvider,
    job: &SpawnJob,
    keys: &SpawnKeys,
) -> Result<InstanceInfo> {
    let mut instance = spawn_preferring_requested_capacity(provider, job, keys).await?;
    debug!(instance_id = %instance.id, capacity_mode = %instance.capacity_mode, "instance launched");

    write_wireguard_config(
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

async fn wait_until_wireguard_ready(launched_instance: Option<&InstanceInfo>) -> Result<()> {
    let instance = launched_instance.ok_or_else(|| InstanceError::LaunchStepMissing {
        step: WIREGUARD_READY_STEP_ID.to_string(),
    })?;
    connectivity::wait_until_ready(&instance.public_ip_v4).await
}

async fn write_wireguard_config(
    provider_name: &CloudProviderName,
    region: &str,
    instance: &InstanceInfo,
    client_private_key: &str,
    server_public_key: &str,
) -> Result<()> {
    let client_config = generate_client_config(
        client_private_key,
        server_public_key,
        &instance.public_ip_v4,
    )?;

    let wireguard_file_path =
        get_wireguard_config_file_path(provider_name, region, &instance.id).await?;

    let mut file = fs::File::create(wireguard_file_path.clone())
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "create",
            path: wireguard_file_path.clone(),
            source,
        })?;
    file.write_all(client_config.as_bytes())
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "write",
            path: wireguard_file_path.clone(),
            source,
        })?;

    #[cfg(unix)]
    {
        let metadata = fs::metadata(wireguard_file_path.clone())
            .await
            .map_err(|source| ConfigurationError::DataFile {
                operation: "read metadata of",
                path: wireguard_file_path.clone(),
                source,
            })?;
        let mut perms = metadata.permissions();
        perms.set_mode(0o600);
        fs::set_permissions(wireguard_file_path.clone(), perms)
            .await
            .map_err(|source| ConfigurationError::DataFile {
                operation: "set permissions on",
                path: wireguard_file_path.clone(),
                source,
            })?;
    }

    if let Some(path_str) = wireguard_file_path.to_str() {
        debug!(path = %path_str, "client config written");
    }

    Ok(())
}

struct SpawnKeys {
    client: KeyPair,
    server: KeyPair,
}

struct KeyPair {
    private_key: String,
    public_key: String,
}

impl SpawnKeys {
    fn generate() -> Self {
        Self {
            client: KeyPair::generate(),
            server: KeyPair::generate(),
        }
    }
}

impl KeyPair {
    fn generate() -> Self {
        let (private_key, public_key) = generate_keypair();
        Self {
            private_key,
            public_key,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spot_is_attempted_only_where_the_provider_offers_it() {
        assert_eq!(
            resolve_capacity_mode(CapacityMode::Spot, true),
            CapacityMode::Spot
        );
        assert_eq!(
            resolve_capacity_mode(CapacityMode::Spot, false),
            CapacityMode::OnDemand
        );
    }

    #[test]
    fn a_regular_request_never_becomes_spot() {
        assert_eq!(
            resolve_capacity_mode(CapacityMode::OnDemand, true),
            CapacityMode::OnDemand
        );
    }
}
