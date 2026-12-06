#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands command arguments to the handler by value"
)]

use std::path::PathBuf;

use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{
        CapacityMode, CloudProviderName, InstanceInfo, PermissionStatus, PricingInfo, Region,
    },
    credentials::ProviderIdentity,
    daemon_client,
    error::{ConfigurationError, CredentialsError, Error, Result},
    instances,
    job_registry::SpawnJobState,
    jobs::{
        enable_region::run_enable_region_job, provision_account::run_provision_account_job,
        spawn::run_spawn_job,
    },
    ledger::LedgerEntry,
    pricing,
    session::{self, ConnectTarget},
    settings::{AutoTerminateSettings, NotificationSettings, UiPreferences},
    tunnel::VpnStatus,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, async_runtime::spawn, ipc::Channel};
use tokio::fs::write;
use tracing::{debug, warn};

use crate::{
    job_observers::{
        EnableRegionEvent, EnableRegionEventForwarder, ProvisionAccountEvent,
        ProvisionAccountEventForwarder, SpawnEventForwarder, SpawnInstanceEvent,
    },
    server_monitor::run_auto_terminate_check,
    vpn_backend::{self, publish_vpn_status},
};

const LOCKDOWN_CONTROL: LockdownControl = if cfg!(target_os = "android") {
    LockdownControl::System
} else if cfg!(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)) {
    LockdownControl::App
} else {
    LockdownControl::Unavailable
};

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LockdownControl {
    App,
    System,
    Unavailable,
}

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LockdownStatus {
    pub enabled: Option<bool>,
    pub control: LockdownControl,
}

#[tauri::command]
#[specta::specta]
pub async fn get_credentials(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Option<ProviderCredentials>> {
    let context = app_handle.state::<AppContext>();
    match ProviderCredentials::load(&context.data_directory, provider).await {
        Ok(credentials) => Ok(Some(credentials)),
        Err(Error::Credentials(CredentialsError::MissingField { .. })) => Ok(None),
        Err(error) => Err(error),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn save_credentials(
    credentials: ProviderCredentials,
    app_handle: AppHandle,
) -> Result<ProviderIdentity> {
    let context = app_handle.state::<AppContext>();
    credentials
        .save(&context.data_directory, &CloudEndpoints::default())
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_provider_identity(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Option<ProviderIdentity>> {
    let context = app_handle.state::<AppContext>();
    ProviderCredentials::load_identity(&context.data_directory, provider).await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_credentials(provider: CloudProviderName, app_handle: AppHandle) -> Result<()> {
    let context = app_handle.state::<AppContext>();
    ProviderCredentials::delete(&context.data_directory, provider).await?;
    context.provider_flags.clear_provisioned(&provider);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn verify_permissions(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Vec<PermissionStatus>> {
    let cloud_provider = app_handle
        .state::<AppContext>()
        .providers
        .create(provider)
        .await?;
    cloud_provider.verify_permissions().await
}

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
pub async fn has_profile(app_handle: AppHandle) -> Result<bool> {
    let configured_providers = app_handle
        .state::<AppContext>()
        .providers
        .list_configured()
        .await?;
    Ok(!configured_providers.is_empty())
}

#[tauri::command]
#[specta::specta]
pub async fn provision_account(
    provider: CloudProviderName,
    on_event: Channel<ProvisionAccountEvent>,
    app_handle: AppHandle,
) -> Result<()> {
    let cloud_provider = app_handle
        .state::<AppContext>()
        .providers
        .create(provider)
        .await?;
    let observer = ProvisionAccountEventForwarder::new(on_event);

    spawn(async move {
        let context = app_handle.state::<AppContext>();
        if let Err(error) = run_provision_account_job(&*cloud_provider, &context, &observer).await {
            debug!(%provider, error = %error.describe(), "provision account job ended with error");
        }
    });

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn enable_region(
    region: String,
    provider: CloudProviderName,
    on_event: Channel<EnableRegionEvent>,
    app_handle: AppHandle,
) -> Result<()> {
    let cloud_provider = app_handle
        .state::<AppContext>()
        .providers
        .create(provider)
        .await?;
    let observer = EnableRegionEventForwarder::new(on_event);

    spawn(async move {
        let context = app_handle.state::<AppContext>();
        if let Err(error) =
            run_enable_region_job(&*cloud_provider, &context, &region, &observer).await
        {
            debug!(%provider, %region, error = %error.describe(), "enable region job ended with error");
        }
    });

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn get_regions(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Vec<Region>> {
    let cloud_provider = app_handle
        .state::<AppContext>()
        .providers
        .create(provider)
        .await?;
    cloud_provider.get_regions().await
}

pub async fn fetch_vpn_status(app_handle: &AppHandle) -> Result<VpnStatus> {
    let context = app_handle.state::<AppContext>();
    daemon_client::fetch_vpn_status(context.daemon_client.as_ref()).await
}

#[tauri::command]
#[specta::specta]
pub async fn connect(
    instance_id: String,
    region: String,
    provider: CloudProviderName,
    public_ip_v4: Option<String>,
    public_ip_v6: Option<String>,
    app_handle: AppHandle,
) -> Result<String> {
    let context = app_handle.state::<AppContext>();
    session::connect(
        &context,
        ConnectTarget {
            provider,
            region,
            instance_id: instance_id.clone(),
            public_ip_v4,
            public_ip_v6,
        },
    )
    .await?;

    let vpn_status = fetch_vpn_status(&app_handle).await?;

    vpn_backend::stop_status_stream()?;
    if let Some(connected_instance) = vpn_status.instance.as_ref()
        && let Err(error) = vpn_backend::start_status_stream(
            &app_handle,
            connected_instance.clone(),
            vpn_status.connected_at,
        )
    {
        warn!(error = %error.describe(), "failed to start metrics stream");
    }

    publish_vpn_status(&app_handle, &vpn_status);

    Ok(format!("Connected to instance {instance_id} successfully."))
}

#[tauri::command]
#[specta::specta]
pub async fn disconnect(app_handle: AppHandle) -> Result<String> {
    vpn_backend::stop_status_stream()?;

    let context = app_handle.state::<AppContext>();
    session::disconnect(context.daemon_client.as_ref()).await?;

    publish_vpn_status(&app_handle, &VpnStatus::disconnected());

    run_auto_terminate_check(&app_handle).await;

    Ok("Disconnected successfully.".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_vpn_status(app_handle: AppHandle) -> Result<VpnStatus> {
    fetch_vpn_status(&app_handle).await
}

#[tauri::command]
#[specta::specta]
pub async fn subscribe_to_vpn_status(app_handle: AppHandle) -> Result<()> {
    let status = fetch_vpn_status(&app_handle).await?;
    let connected_instance = status.instance.ok_or_else(|| -> Error {
        ConfigurationError::InvalidValue {
            field: "vpn_status",
            reason: "not connected to VPN",
        }
        .into()
    })?;

    vpn_backend::start_status_subscription(&app_handle, connected_instance, status.connected_at)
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
pub async fn save_file(path: String, content: String) -> Result<()> {
    debug!("writing file: {path}");
    write(&path, content).await.map_err(|source| -> Error {
        ConfigurationError::DataFile {
            operation: "write",
            path: PathBuf::from(&path),
            source,
        }
        .into()
    })
}

#[tauri::command]
#[specta::specta]
pub async fn get_ledger(app_handle: AppHandle) -> Result<Vec<LedgerEntry>> {
    let context = app_handle.state::<AppContext>();
    Ok(pricing::list_ledger_entries_with_pricing(&context).await)
}

#[tauri::command]
#[specta::specta]
pub fn get_enabled_regions(
    provider: CloudProviderName,
    context: State<'_, AppContext>,
) -> Vec<String> {
    context.provider_flags.list_enabled_regions(&provider)
}

#[tauri::command]
#[specta::specta]
pub fn get_notification_settings(context: State<'_, AppContext>) -> NotificationSettings {
    context.settings.load_notification_settings()
}

#[tauri::command]
#[specta::specta]
pub fn save_notification_settings(context: State<'_, AppContext>, settings: NotificationSettings) {
    context.settings.save_notification_settings(settings);
}

#[tauri::command]
#[specta::specta]
pub fn get_auto_terminate_settings(context: State<'_, AppContext>) -> AutoTerminateSettings {
    context.settings.load_auto_terminate_settings()
}

#[tauri::command]
#[specta::specta]
pub fn save_auto_terminate_settings(
    context: State<'_, AppContext>,
    settings: AutoTerminateSettings,
) {
    context.settings.save_auto_terminate_settings(settings);
}

#[tauri::command]
#[specta::specta]
pub async fn get_lockdown_status(app_handle: AppHandle) -> LockdownStatus {
    let context = app_handle.state::<AppContext>();
    let enabled = match session::fetch_lockdown(context.daemon_client.as_ref()).await {
        Ok(enabled) => Some(enabled),
        Err(error) => {
            warn!(error = %error.describe(), "failed to read the lockdown state");
            None
        }
    };
    LockdownStatus {
        enabled,
        control: LOCKDOWN_CONTROL,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn set_lockdown(enabled: bool, app_handle: AppHandle) -> Result<()> {
    let context = app_handle.state::<AppContext>();
    session::set_lockdown(context.daemon_client.as_ref(), enabled).await
}

#[tauri::command]
#[specta::specta]
pub fn open_system_vpn_settings(app_handle: AppHandle) -> Result<()> {
    vpn_backend::open_system_vpn_settings(&app_handle)
}

#[tauri::command]
#[specta::specta]
pub fn get_ui_preferences(context: State<'_, AppContext>) -> UiPreferences {
    context.settings.load_ui_preferences()
}

#[tauri::command]
#[specta::specta]
pub fn save_ui_preferences(context: State<'_, AppContext>, preferences: UiPreferences) {
    context.settings.save_ui_preferences(preferences);
}
