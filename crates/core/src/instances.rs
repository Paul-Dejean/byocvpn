pub mod connectivity;
pub mod monitor;
pub mod pricing;
pub mod server_startup;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use tokio::{fs, task::JoinSet};
use tracing::{info, warn};

use crate::{
    app_context::AppContext,
    cloud_provider::{CloudProviderName, InstanceInfo, InstanceState, TerminateInstanceParams},
    daemon::{client::fetch_vpn_status, session},
    error::{ConfigurationError, Error, InstanceError, Result},
    instances::connectivity::ProbeStatus,
    provider_factory::ProviderFactory,
    storage::data_directory::locate_wireguard_config_file,
};

#[derive(Debug)]
pub struct InstanceListing {
    pub instances: Vec<InstanceInfo>,
    pub failures: Vec<ProviderListingFailure>,
}

#[derive(Debug)]
pub struct ProviderListingFailure {
    pub provider: CloudProviderName,
    pub error: Error,
}

pub async fn list_instances(
    context: &AppContext,
    provider_filter: Option<CloudProviderName>,
    region: Option<&str>,
) -> Result<InstanceListing> {
    let provider_names = match provider_filter {
        Some(provider_name) => vec![provider_name],
        None => context.providers.list_configured().await?,
    };

    let mut listing_tasks = JoinSet::new();
    for provider_name in provider_names.clone() {
        let factory = Arc::clone(&context.providers);
        let region = region.map(str::to_string);
        listing_tasks.spawn(async move {
            let outcome = list_provider_instances(&*factory, provider_name, region).await;
            (provider_name, outcome)
        });
    }

    let mut outcomes = HashMap::new();
    while let Some(joined) = listing_tasks.join_next().await {
        match joined {
            Ok((provider_name, outcome)) => {
                outcomes.insert(provider_name, outcome);
            }
            Err(error) => warn!(%error, "instance listing task failed"),
        }
    }

    let mut instances = Vec::new();
    let mut queried_providers = Vec::new();
    let mut failures = Vec::new();
    for provider_name in provider_names {
        match outcomes.remove(&provider_name) {
            Some(Ok(found)) => {
                queried_providers.push(provider_name);
                instances.extend(found);
            }
            Some(Err(error)) => failures.push(ProviderListingFailure {
                provider: provider_name,
                error,
            }),
            None => {}
        }
    }

    let running_ids: HashSet<&str> = instances
        .iter()
        .filter(|instance| !instance.state.is_gone())
        .map(|instance| instance.id.as_str())
        .collect();
    context
        .ledger
        .reconcile_terminated(&running_ids, &queried_providers);
    instances.retain(|instance| instance.state.is_listed());

    refresh_instance_states(context, &mut instances).await;

    Ok(InstanceListing {
        instances,
        failures,
    })
}

pub async fn require_instance(context: &AppContext, instance_id: &str) -> Result<InstanceInfo> {
    find_instance(context, instance_id).await?.ok_or_else(|| {
        InstanceError::NotFound {
            instance_id: instance_id.to_string(),
        }
        .into()
    })
}

pub async fn find_instance(
    context: &AppContext,
    instance_id: &str,
) -> Result<Option<InstanceInfo>> {
    let listing = list_instances(context, None, None).await?;
    Ok(listing
        .instances
        .into_iter()
        .find(|instance| instance.id == instance_id))
}

pub async fn terminate_instance(
    context: &AppContext,
    provider_name: CloudProviderName,
    region: &str,
    instance_id: &str,
) -> Result<()> {
    disconnect_if_connected_to(context, instance_id).await?;

    let provider = context.providers.create(provider_name).await?;
    match provider
        .terminate_instance(&TerminateInstanceParams {
            region,
            instance_id,
        })
        .await
    {
        Err(error) if error.is_not_found() => {
            info!(%instance_id, "instance already gone at the provider");
        }
        outcome => outcome?,
    }

    let wireguard_file_path =
        locate_wireguard_config_file(&context.data_directory, &provider_name, region, instance_id)
            .await?;
    if fs::metadata(&wireguard_file_path).await.is_ok() {
        fs::remove_file(&wireguard_file_path)
            .await
            .map_err(|source| ConfigurationError::DataFile {
                operation: "remove",
                path: wireguard_file_path.clone(),
                source,
            })?;
    }

    context.ledger.mark_terminated(instance_id);
    info!(%instance_id, "instance terminated");
    Ok(())
}

async fn disconnect_if_connected_to(context: &AppContext, instance_id: &str) -> Result<()> {
    let status = fetch_vpn_status(context.daemon_client.as_ref()).await?;
    let is_connected_to_instance = status.is_connected()
        && status
            .instance
            .is_some_and(|connected| connected.instance_id == instance_id);
    if is_connected_to_instance {
        info!(%instance_id, "disconnecting before terminating");
        session::disconnect(context.daemon_client.as_ref()).await?;
    }
    Ok(())
}

async fn list_provider_instances(
    factory: &dyn ProviderFactory,
    provider_name: CloudProviderName,
    region: Option<String>,
) -> Result<Vec<InstanceInfo>> {
    let provider = factory.create(provider_name).await?;
    provider.list_instances(region.as_deref()).await
}

async fn refresh_instance_states(context: &AppContext, instances: &mut [InstanceInfo]) {
    let in_progress_ids = context.spawn_jobs.list_instance_ids_in_progress();

    let mut probe_tasks = JoinSet::new();
    for instance in instances.iter() {
        if instance.state != InstanceState::Running || in_progress_ids.contains(&instance.id) {
            continue;
        }
        let instance_id = instance.id.clone();
        let public_ip_v4 = instance.public_ip_v4.clone();
        let readiness_probe = Arc::clone(&context.readiness_probe);
        probe_tasks.spawn(async move {
            let status = readiness_probe.probe_status(&public_ip_v4).await;
            (instance_id, status)
        });
    }

    let mut probe_results = HashMap::new();
    while let Some(joined) = probe_tasks.join_next().await {
        if let Ok((instance_id, status)) = joined {
            probe_results.insert(instance_id, status);
        }
    }

    for instance in instances.iter_mut() {
        if in_progress_ids.contains(&instance.id) {
            instance.state = InstanceState::Installing;
            continue;
        }
        match probe_results.remove(&instance.id) {
            Some(ProbeStatus::Ready) => {
                context.ledger.mark_setup_complete(&instance.id);
                instance.state = InstanceState::Running;
            }
            Some(ProbeStatus::Error(reason)) => {
                instance.state = InstanceState::Error;
                instance.error_reason = Some(reason);
            }
            Some(ProbeStatus::Installing) => {
                instance.state = InstanceState::Installing;
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;
