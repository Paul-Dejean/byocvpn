use std::{
    collections::{BTreeMap, HashMap},
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::{
    app_context::AppContext,
    cloud_provider::{CapacityMode, CloudProviderName, PricingInfo},
    error::Result,
    json_store::JsonFileStore,
    ledger::LedgerEntry,
};

const ON_DEMAND_PRICING_CACHE_MAX_AGE_HOURS: i64 = 24 * 7;
const SPOT_PRICING_CACHE_MAX_AGE_HOURS: i64 = 1;
const FAILED_LOOKUP_RETRY_INTERVAL: Duration = Duration::from_hours(1);

pub async fn resolve_instance_pricing(
    context: &AppContext,
    provider_name: CloudProviderName,
    region: &str,
    instance_type: &str,
    capacity_mode: CapacityMode,
) -> Result<PricingInfo> {
    let cache_key = build_cache_key(provider_name, region, instance_type, capacity_mode);
    if let Some(pricing) = context
        .pricing_cache
        .get_fresh(&cache_key, select_cache_max_age(capacity_mode))
    {
        return Ok(pricing);
    }
    let provider = context.providers.create(provider_name).await?;
    let pricing = provider
        .fetch_pricing(region, instance_type, capacity_mode)
        .await?;
    context.pricing_cache.insert(cache_key, &pricing);
    Ok(pricing)
}

pub async fn list_ledger_entries_with_pricing(context: &AppContext) -> Vec<LedgerEntry> {
    let mut entries = context.ledger.all_entries();
    for entry in &mut entries {
        if entry.pricing.is_some() {
            continue;
        }
        let lookup_key = build_cache_key(
            entry.provider,
            &entry.region,
            &entry.instance_type,
            entry.capacity_mode,
        );
        if context.pricing_cache.has_recently_failed(&lookup_key) {
            continue;
        }
        match resolve_instance_pricing(
            context,
            entry.provider,
            &entry.region,
            &entry.instance_type,
            entry.capacity_mode,
        )
        .await
        {
            Ok(pricing) => {
                context.ledger.set_pricing(&entry.instance_id, pricing);
                entry.pricing = Some(pricing);
            }
            Err(error) => {
                warn!(instance_id = %entry.instance_id, %error, "pricing not recorded for ledger entry");
                context.pricing_cache.record_failure(lookup_key);
            }
        }
    }
    entries
}

#[derive(Debug)]
pub struct PricingCache {
    store: JsonFileStore<PricingCacheData>,
    failed_lookups: Mutex<HashMap<String, Instant>>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PricingCacheData {
    #[serde(default)]
    entries: BTreeMap<String, CachedPricing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedPricing {
    pricing: PricingInfo,
    fetched_at: Timestamp,
}

impl PricingCache {
    pub const FILE_NAME: &'static str = "pricing-cache.json";

    pub fn open() -> Result<Self> {
        Ok(Self {
            store: JsonFileStore::open(Self::FILE_NAME)?,
            failed_lookups: Mutex::new(HashMap::new()),
        })
    }

    pub fn get_fresh(&self, cache_key: &str, max_age: SignedDuration) -> Option<PricingInfo> {
        self.store.read(|data| {
            data.entries
                .get(cache_key)
                .filter(|cached| Timestamp::now().duration_since(cached.fetched_at) < max_age)
                .map(|cached| cached.pricing)
        })
    }

    pub fn insert(&self, cache_key: String, pricing: &PricingInfo) {
        self.store.modify(|data| {
            data.entries.insert(
                cache_key,
                CachedPricing {
                    pricing: *pricing,
                    fetched_at: Timestamp::now(),
                },
            );
        });
    }

    fn has_recently_failed(&self, lookup_key: &str) -> bool {
        self.lock_failed_lookups()
            .get(lookup_key)
            .is_some_and(|failed_at| failed_at.elapsed() < FAILED_LOOKUP_RETRY_INTERVAL)
    }

    fn record_failure(&self, lookup_key: String) {
        self.lock_failed_lookups()
            .insert(lookup_key, Instant::now());
    }

    fn lock_failed_lookups(&self) -> MutexGuard<'_, HashMap<String, Instant>> {
        self.failed_lookups
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn build_cache_key(
    provider: CloudProviderName,
    region: &str,
    instance_type: &str,
    capacity_mode: CapacityMode,
) -> String {
    match capacity_mode {
        CapacityMode::OnDemand => format!("{provider}/{region}/{instance_type}"),
        CapacityMode::Spot => format!("{provider}/{region}/{instance_type}/{capacity_mode}"),
    }
}

const fn select_cache_max_age(capacity_mode: CapacityMode) -> SignedDuration {
    match capacity_mode {
        CapacityMode::OnDemand => SignedDuration::from_hours(ON_DEMAND_PRICING_CACHE_MAX_AGE_HOURS),
        CapacityMode::Spot => SignedDuration::from_hours(SPOT_PRICING_CACHE_MAX_AGE_HOURS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_demand_entries_keep_the_key_they_had_before_spot_existed() {
        assert_eq!(
            build_cache_key(
                CloudProviderName::Aws,
                "eu-west-3",
                "t3.micro",
                CapacityMode::OnDemand
            ),
            "aws/eu-west-3/t3.micro"
        );
    }

    #[test]
    fn spot_prices_are_cached_apart_from_on_demand_prices() {
        assert_eq!(
            build_cache_key(
                CloudProviderName::Gcp,
                "europe-west9",
                "e2-micro",
                CapacityMode::Spot
            ),
            "gcp/europe-west9/e2-micro/spot"
        );
    }

    #[test]
    fn spot_prices_expire_sooner_than_on_demand_prices() {
        assert!(
            select_cache_max_age(CapacityMode::Spot) < select_cache_max_age(CapacityMode::OnDemand)
        );
    }
}
