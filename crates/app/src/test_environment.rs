use std::{
    env::{var, var_os},
    path::PathBuf,
    sync::Arc,
};

use byocvpn_core::{
    app_context::AppContext,
    error::Result,
    managed_resources::ResourceNamespace,
    test_support::{TestDaemonClient, TestReadinessProbe},
};

use crate::{
    cloud_endpoints::CloudEndpoints, stored_credentials_factory::StoredCredentialsProviderFactory,
};

pub const TEST_DATA_DIRECTORY_VARIABLE: &str = "BYOCVPN_TEST_DATA_DIRECTORY";
pub const TEST_CLOUD_URL_VARIABLE: &str = "BYOCVPN_TEST_CLOUD_URL";

pub(crate) fn open_test_app_context() -> Result<Option<AppContext>> {
    let Some(data_directory) = var_os(TEST_DATA_DIRECTORY_VARIABLE).map(PathBuf::from) else {
        return Ok(None);
    };
    let Ok(cloud_url) = var(TEST_CLOUD_URL_VARIABLE) else {
        return Ok(None);
    };

    let providers = StoredCredentialsProviderFactory::with_endpoints(
        data_directory.clone(),
        CloudEndpoints::rooted_at(&cloud_url),
    )
    .in_namespace(ResourceNamespace::from_environment()?);
    AppContext::open_in(
        data_directory,
        Arc::new(providers),
        Arc::new(TestDaemonClient::new().stopped()),
        Arc::new(TestReadinessProbe::new()),
    )
    .map(Some)
}
