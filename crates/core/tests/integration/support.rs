pub mod server_container;

use std::{path::Path, sync::Arc};

use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::CloudProviderName,
    daemon::session::ConnectTarget,
    error::Result,
    test_support::{TestDaemonClient, TestProviderFactory, TestReadinessProbe},
};

pub fn open_context(
    data_directory: &Path,
    providers: TestProviderFactory,
    daemon: &TestDaemonClient,
    readiness_probe: TestReadinessProbe,
) -> Result<AppContext> {
    AppContext::open_in(
        data_directory.to_path_buf(),
        Arc::new(providers),
        Arc::new(daemon.clone()),
        Arc::new(readiness_probe),
    )
}

pub fn build_connect_target() -> ConnectTarget {
    ConnectTarget {
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        instance_id: "i-0123456789abcdef0".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
    }
}
