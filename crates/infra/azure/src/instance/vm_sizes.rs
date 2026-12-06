use std::collections::HashMap;

use byocvpn_core::cloud_provider::CapacityMode;
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use tracing::{debug, warn};

use crate::{
    client::AzureClient,
    error::Result,
    image::{IMAGE_GENERATION, ImageArchitecture},
    models::{ResourceSku, ResourceSkuListResponse},
    pricing::fetch_vm_hourly_rates,
};

const API_VERSION_RESOURCE_SKUS: &str = "2021-07-01";
const VIRTUAL_MACHINE_RESOURCE_TYPE: &str = "virtualMachines";
const LOCATION_RESTRICTION_TYPE: &str = "Location";
const RETIREMENT_DATE_FORMAT: &str = "%m/%d/%Y";
const MIN_MEMORY_GB: f64 = 1.0;
const MAX_MEMORY_GB: f64 = 8.0;
const MAX_VCPUS: f64 = 2.0;
const MIN_YEARS_BEFORE_RETIREMENT: i16 = 1;
const MAX_SIZES_TO_TRY: usize = 6;

const REFERENCE_SIZES: &[ReferenceSize] = &[
    ReferenceSize::new("Standard_B2ats_v2", 0.0094, true),
    ReferenceSize::new("Standard_B2ts_v2", 0.0104, true),
    ReferenceSize::new("Standard_B1s", 0.0104, false),
    ReferenceSize::new("Standard_F1als_v7", 0.0605, true),
    ReferenceSize::new("Standard_D2als_v6", 0.0804, true),
    ReferenceSize::new("Standard_D2ls_v5", 0.085, true),
    ReferenceSize::new("Standard_D2s_v3", 0.096, true),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmSize {
    pub name: String,
    pub architecture: ImageArchitecture,
}

struct ReferenceSize {
    name: &'static str,
    reference_hourly_rate: f64,
    is_spot_capable: bool,
}

impl ReferenceSize {
    const fn new(name: &'static str, reference_hourly_rate: f64, is_spot_capable: bool) -> Self {
        Self {
            name,
            reference_hourly_rate,
            is_spot_capable,
        }
    }
}

pub async fn rank_vm_sizes(
    client: &AzureClient,
    location: &str,
    capacity_mode: CapacityMode,
) -> Vec<VmSize> {
    match look_up_ranked_sizes(client, location, capacity_mode).await {
        Ok(vm_sizes) if !vm_sizes.is_empty() => {
            debug!(%location, %capacity_mode, count = vm_sizes.len(), "vm sizes ranked by price");
            vm_sizes
        }
        Ok(_) => {
            warn!(%location, %capacity_mode, "no usable vm size reported, using the reference sizes");
            build_reference_sizes(capacity_mode)
        }
        Err(error) => {
            warn!(%location, %error, "failed to look up vm sizes, using the reference sizes");
            build_reference_sizes(capacity_mode)
        }
    }
}

async fn look_up_ranked_sizes(
    client: &AzureClient,
    location: &str,
    capacity_mode: CapacityMode,
) -> Result<Vec<VmSize>> {
    let resource_skus = list_resource_skus(client, location).await?;
    let candidates = select_candidates(
        &resource_skus,
        capacity_mode,
        TimeZone::UTC.to_datetime(Timestamp::now()).date(),
    );
    let candidate_names: Vec<&str> = candidates
        .iter()
        .map(|candidate| candidate.name.as_str())
        .collect();
    let hourly_rates = fetch_vm_hourly_rates(
        client.get_retail_prices_url(),
        location,
        &candidate_names,
        capacity_mode,
    )
    .await?;
    Ok(rank_candidates(candidates, &hourly_rates))
}

async fn list_resource_skus(client: &AzureClient, location: &str) -> Result<Vec<ResourceSku>> {
    let path = client.build_subscription_path("/providers/Microsoft.Compute/skus");
    let mut url = format!(
        "{}&$filter=location%20eq%20'{location}'",
        client.build_arm_url(&path, API_VERSION_RESOURCE_SKUS)
    );
    let mut resource_skus = Vec::new();
    loop {
        let page: ResourceSkuListResponse = client.get(&url).await?;
        resource_skus.extend(page.value);
        match page.next_link.filter(|link| !link.is_empty()) {
            Some(next_link) => url = next_link,
            None => return Ok(resource_skus),
        }
    }
}

fn select_candidates(
    resource_skus: &[ResourceSku],
    capacity_mode: CapacityMode,
    today: Date,
) -> Vec<VmSize> {
    resource_skus
        .iter()
        .filter(|resource_sku| {
            resource_sku.resource_type.as_deref() == Some(VIRTUAL_MACHINE_RESOURCE_TYPE)
        })
        .filter(|resource_sku| !is_blocked_in_location(resource_sku))
        .filter(|resource_sku| can_run_the_server(resource_sku, capacity_mode))
        .filter(|resource_sku| !is_retiring_soon(resource_sku, today))
        .filter_map(|resource_sku| {
            let architecture = resource_sku
                .find_capability("CpuArchitectureType")
                .and_then(ImageArchitecture::from_capability)?;
            Some(VmSize {
                name: resource_sku.name.clone()?,
                architecture,
            })
        })
        .collect()
}

fn is_blocked_in_location(resource_sku: &ResourceSku) -> bool {
    resource_sku.restrictions.iter().any(|restriction| {
        restriction.restriction_type.as_deref() == Some(LOCATION_RESTRICTION_TYPE)
    })
}

fn can_run_the_server(resource_sku: &ResourceSku, capacity_mode: CapacityMode) -> bool {
    let read_number = |capability_name: &str| {
        resource_sku
            .find_capability(capability_name)
            .and_then(|value| value.parse::<f64>().ok())
    };
    let boots_the_image = resource_sku
        .find_capability("HyperVGenerations")
        .is_some_and(|generations| {
            generations
                .split(',')
                .any(|generation| generation.trim() == IMAGE_GENERATION)
        });
    let has_enough_memory = read_number("MemoryGB")
        .is_some_and(|memory_gb| (MIN_MEMORY_GB..=MAX_MEMORY_GB).contains(&memory_gb));
    let is_small = read_number("vCPUs").is_some_and(|vcpus| vcpus <= MAX_VCPUS);
    let is_confidential = resource_sku
        .find_capability("ConfidentialComputingType")
        .is_some();
    let supports_capacity_mode = capacity_mode == CapacityMode::OnDemand
        || resource_sku.find_capability("LowPriorityCapable") == Some("True");

    boots_the_image && has_enough_memory && is_small && !is_confidential && supports_capacity_mode
}

fn is_retiring_soon(resource_sku: &ResourceSku, today: Date) -> bool {
    let Some(retirement_date) = resource_sku
        .find_capability("RetirementDateUtc")
        .and_then(|value| Date::strptime(RETIREMENT_DATE_FORMAT, value).ok())
    else {
        return false;
    };
    today
        .checked_add(MIN_YEARS_BEFORE_RETIREMENT.years())
        .is_ok_and(|earliest_accepted_retirement| retirement_date < earliest_accepted_retirement)
}

fn rank_candidates(candidates: Vec<VmSize>, hourly_rates: &HashMap<String, f64>) -> Vec<VmSize> {
    let mut priced_candidates: Vec<(f64, VmSize)> = candidates
        .into_iter()
        .filter_map(|candidate| {
            let hourly_rate = hourly_rates
                .get(&candidate.name)
                .copied()
                .or_else(|| find_reference_hourly_rate(&candidate.name))?;
            Some((hourly_rate, candidate))
        })
        .collect();
    priced_candidates.sort_by(|(left_rate, left_size), (right_rate, right_size)| {
        left_rate
            .total_cmp(right_rate)
            .then_with(|| left_size.name.cmp(&right_size.name))
    });
    priced_candidates
        .into_iter()
        .map(|(_hourly_rate, vm_size)| vm_size)
        .take(MAX_SIZES_TO_TRY)
        .collect()
}

fn find_reference_hourly_rate(vm_size_name: &str) -> Option<f64> {
    REFERENCE_SIZES
        .iter()
        .find(|reference_size| reference_size.name == vm_size_name)
        .map(|reference_size| reference_size.reference_hourly_rate)
}

fn build_reference_sizes(capacity_mode: CapacityMode) -> Vec<VmSize> {
    REFERENCE_SIZES
        .iter()
        .filter(|reference_size| {
            capacity_mode == CapacityMode::OnDemand || reference_size.is_spot_capable
        })
        .map(|reference_size| VmSize {
            name: reference_size.name.to_string(),
            architecture: ImageArchitecture::X64,
        })
        .collect()
}

#[cfg(test)]
mod tests;
