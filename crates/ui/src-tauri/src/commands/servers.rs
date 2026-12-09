use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CapacityMode, CloudProviderName, InstanceInfo, PricingInfo},
    error::Result,
    instances,
    instances::pricing,
    jobs::{registry::SpawnJobState, spawn::run_spawn_job},
    storage::ledger::LedgerEntry,
};
use tauri::{AppHandle, Manager, async_runtime::spawn, ipc::Channel};
use tracing::{debug, warn};

use crate::observers::spawn::{SpawnEventForwarder, SpawnInstanceEvent};

#[tauri::command]
#[specta::specta]
pub async fn spawn_instance(
    region: String,
    provider: CloudProviderName,
    capacity_mode: CapacityMode,
    on_event: Channel<SpawnInstanceEvent>,
    app_handle: AppHandle,
) -> Result<()> {
    let cloud_provider = app_handle
        .state::<AppContext>()
        .providers
        .create(provider)
        .await?;
    let observer = SpawnEventForwarder::new(app_handle.clone(), on_event);

    spawn(async move {
        let context = app_handle.state::<AppContext>();
        if let Err(error) = run_spawn_job(
            &*cloud_provider,
            &context,
            &region,
            capacity_mode,
            &observer,
        )
        .await
        {
            debug!(%region, error = %error.describe(), "spawn job ended with error");
        }
    });

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn list_active_spawn_jobs(app_handle: AppHandle) -> Result<Vec<SpawnJobState>> {
    Ok(app_handle.state::<AppContext>().spawn_jobs.list())
}

#[tauri::command]
#[specta::specta]
pub async fn dismiss_spawn_job(job_id: String, app_handle: AppHandle) -> Result<()> {
    app_handle
        .state::<AppContext>()
        .spawn_jobs
        .deregister(&job_id);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn terminate_instance(
    instance_id: String,
    region: String,
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<String> {
    let context = app_handle.state::<AppContext>();
    instances::terminate_instance(&context, provider, &region, &instance_id).await?;
    Ok(format!("Instance {instance_id} terminated successfully."))
}

#[tauri::command]
#[specta::specta]
pub async fn list_instances(
    region: Option<String>,
    app_handle: AppHandle,
) -> Result<Vec<InstanceInfo>> {
    let context = app_handle.state::<AppContext>();
    let listing = instances::list_instances(&context, None, region.as_deref()).await?;
    for failure in &listing.failures {
        warn!(provider = %failure.provider, error = %failure.error, "failed to list instances");
    }
    Ok(listing.instances)
}

#[tauri::command]
#[specta::specta]
pub async fn get_instance_pricing(
    provider: CloudProviderName,
    region: String,
    instance_type: String,
    capacity_mode: CapacityMode,
    app_handle: AppHandle,
) -> Result<PricingInfo> {
    let context = app_handle.state::<AppContext>();
    pricing::resolve_instance_pricing(&context, provider, &region, &instance_type, capacity_mode)
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_ledger(app_handle: AppHandle) -> Result<Vec<LedgerEntry>> {
    let context = app_handle.state::<AppContext>();
    Ok(pricing::list_ledger_entries_with_pricing(&context).await)
}
