#![forbid(unsafe_code)]

pub mod cloud_endpoints;
pub mod provider_credentials;
pub mod stored_credentials_factory;
#[cfg(feature = "test-util")]
pub mod test_environment;

use std::sync::Arc;

use byocvpn_core::{
    app_context::AppContext,
    daemon::client::{DaemonClient, IpcDaemonClient},
    error::Result,
    instances::connectivity::StatusPortProbe,
    managed_resources::ResourceNamespace,
    storage::data_directory::get_data_directory,
};
pub use cloud_endpoints::CloudEndpoints;
pub use provider_credentials::ProviderCredentials;
pub use stored_credentials_factory::StoredCredentialsProviderFactory;

pub fn open_app_context() -> Result<AppContext> {
    #[cfg(feature = "test-util")]
    if let Some(test_context) = test_environment::open_test_app_context()? {
        return Ok(test_context);
    }
    open_app_context_with_daemon_client(Arc::new(IpcDaemonClient))
}

pub fn open_app_context_with_daemon_client(
    daemon_client: Arc<dyn DaemonClient>,
) -> Result<AppContext> {
    let data_directory = get_data_directory()?;
    let providers = StoredCredentialsProviderFactory::new(data_directory.clone())
        .in_namespace(ResourceNamespace::from_environment()?);
    AppContext::open_in(
        data_directory,
        Arc::new(providers),
        daemon_client,
        Arc::new(StatusPortProbe),
    )
}
