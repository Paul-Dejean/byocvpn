use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CloudProviderName, PermissionStatus},
    error::{CredentialsError, Error, Result},
    storage::credentials::ProviderIdentity,
};
use tauri::{AppHandle, Manager};

#[tauri::command]
#[specta::specta]
pub async fn get_credentials(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Option<ProviderCredentials>> {
    let context = app_handle.state::<AppContext>();
    match ProviderCredentials::load(context.storage.data_directory(), provider).await {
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
        .save(context.storage.data_directory(), &CloudEndpoints::default())
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_provider_identity(
    provider: CloudProviderName,
    app_handle: AppHandle,
) -> Result<Option<ProviderIdentity>> {
    let context = app_handle.state::<AppContext>();
    ProviderCredentials::load_identity(context.storage.data_directory(), provider).await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_credentials(provider: CloudProviderName, app_handle: AppHandle) -> Result<()> {
    let context = app_handle.state::<AppContext>();
    ProviderCredentials::delete(context.storage.data_directory(), provider).await?;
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
pub async fn has_profile(app_handle: AppHandle) -> Result<bool> {
    let configured_providers = app_handle
        .state::<AppContext>()
        .providers
        .list_configured()
        .await?;
    Ok(!configured_providers.is_empty())
}
