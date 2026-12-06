use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    path::PathBuf,
    sync::Arc,
};

use crate::{
    config::get_data_directory,
    connectivity::{ReadinessProbe, StatusPortProbe},
    daemon_client::DaemonClient,
    error::Result,
    job_registry::SpawnJobRegistry,
    ledger::Ledger,
    pricing::PricingCache,
    provider_factory::ProviderFactory,
    provider_flags::ProviderFlags,
    server_monitor::UptimeNoticeTracker,
    settings::Settings,
};

impl Debug for AppContext {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.debug_struct("AppContext").finish_non_exhaustive()
    }
}

pub struct AppContext {
    pub ledger: Ledger,
    pub settings: Settings,
    pub provider_flags: ProviderFlags,
    pub pricing_cache: PricingCache,
    pub spawn_jobs: SpawnJobRegistry,
    pub uptime_notices: UptimeNoticeTracker,
    pub providers: Arc<dyn ProviderFactory>,
    pub daemon_client: Arc<dyn DaemonClient>,
    pub readiness_probe: Arc<dyn ReadinessProbe>,
    pub data_directory: PathBuf,
}

impl AppContext {
    pub fn open(
        providers: Arc<dyn ProviderFactory>,
        daemon_client: Arc<dyn DaemonClient>,
    ) -> Result<Self> {
        Self::open_in(
            get_data_directory()?,
            providers,
            daemon_client,
            Arc::new(StatusPortProbe),
        )
    }

    pub fn open_in(
        data_directory: PathBuf,
        providers: Arc<dyn ProviderFactory>,
        daemon_client: Arc<dyn DaemonClient>,
        readiness_probe: Arc<dyn ReadinessProbe>,
    ) -> Result<Self> {
        Ok(Self {
            ledger: Ledger::open_in(&data_directory)?,
            settings: Settings::open_in(&data_directory)?,
            provider_flags: ProviderFlags::open_in(&data_directory)?,
            pricing_cache: PricingCache::open_in(&data_directory)?,
            spawn_jobs: SpawnJobRegistry::default(),
            uptime_notices: UptimeNoticeTracker::default(),
            providers,
            daemon_client,
            readiness_probe,
            data_directory,
        })
    }
}
