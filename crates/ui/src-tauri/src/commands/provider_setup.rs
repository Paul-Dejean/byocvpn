use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CloudProviderName, Region},
    error::Result,
    jobs::{enable_region::run_enable_region_job, provision_account::run_provision_account_job},
};
use tauri::{AppHandle, Manager, State, async_runtime::spawn, ipc::Channel};
use tracing::debug;

use crate::observers::{
    enable_region::{EnableRegionEvent, EnableRegionEventForwarder},
    provision_account::{ProvisionAccountEvent, ProvisionAccountEventForwarder},
};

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

#[tauri::command]
#[specta::specta]
pub fn get_enabled_regions(
    provider: CloudProviderName,
    context: State<'_, AppContext>,
) -> Vec<String> {
    context.provider_flags.list_enabled_regions(&provider)
}
