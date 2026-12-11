use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    path::PathBuf,
    sync::Arc,
};

use crate::{
    daemon::client::DaemonClient,
    error::Result,
    instances::{
        connectivity::ReadinessProbe, monitor::UptimeNoticeTracker, pricing::PricingCache,
    },
    jobs::registry::SpawnJobRegistry,
    provider_factory::ProviderFactory,
    storage::{
        ledger::Ledger, provider_flags::ProviderFlags, settings::Settings,
        storage_layout::StorageLayout,
    },
};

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
    pub storage: StorageLayout,
}

impl AppContext {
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
            storage: StorageLayout::rooted_at(data_directory),
        })
    }
}

impl Debug for AppContext {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.debug_struct("AppContext").finish_non_exhaustive()
    }
}
