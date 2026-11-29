use std::collections::HashMap;

use byocvpn_core::cloud_provider::{CapacityMode, PricingInfo};
use futures::future::try_join_all;
use reqwest::{Client as HttpClient, Method, RequestBuilder};
use serde::Deserialize;
use serde_json::from_str;
use tokio::time::Duration;

use crate::{
    error::{ApiRequest, AzureError, Result},
    instance::OS_DISK_SIZE_GB,
};

const RETAIL_PRICES_URL: &str = "https://prices.azure.com/api/retail/prices";
const RETAIL_PRICES_API_VERSION: &str = "2023-01-01-preview";
const REQUEST_TIMEOUT_SECS: u64 = 15;

const PUBLIC_IP_COUNT_PER_VM: f64 = 2.0;
const PUBLIC_IP_METER_NAME: &str = "Standard IPv4 Static Public IP";
const OS_DISK_PRODUCT_NAME: &str = "Premium SSD Managed Disks";
const OS_DISK_SKU_NAME: &str = "P4 LRS";
const OS_DISK_METER_NAME: &str = "P4 LRS Disk";
const EGRESS_PRODUCT_NAME: &str = "Rtn Preference: MGN";
const EGRESS_METER_NAME: &str = "Standard Data Transfer Out";
const HOURLY_UNIT_OF_MEASURE: &str = "1 Hour";
const SPOT_SKU_MARKER: &str = "Spot";
const LOW_PRIORITY_SKU_MARKER: &str = "Low Priority";
const WINDOWS_PRODUCT_MARKER: &str = "Windows";
const CLOUD_SERVICES_PRODUCT_MARKER: &str = "Cloud Services";
const VM_SIZES_PER_PRICE_QUERY: usize = 12;

pub async fn fetch_pricing(
    region: &str,
    vm_size: &str,
    capacity_mode: CapacityMode,
) -> Result<PricingInfo> {
    let http = HttpClient::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(AzureError::HttpClientBuild)?;

    let vm_filter = format!(
        "serviceName eq 'Virtual Machines' and armRegionName eq '{region}' and armSkuName eq '{vm_size}' and priceType eq 'Consumption'"
    );
    let public_ip_filter = format!(
        "serviceName eq 'Virtual Network' and armRegionName eq '{region}' and meterName eq '{PUBLIC_IP_METER_NAME}' and priceType eq 'Consumption'"
    );
    let os_disk_filter = format!(
        "serviceName eq 'Storage' and armRegionName eq '{region}' and productName eq '{OS_DISK_PRODUCT_NAME}' and skuName eq '{OS_DISK_SKU_NAME}' and meterName eq '{OS_DISK_METER_NAME}' and priceType eq 'Consumption'"
    );
    let egress_filter = format!(
        "serviceName eq 'Bandwidth' and armRegionName eq '{region}' and productName eq '{EGRESS_PRODUCT_NAME}' and meterName eq '{EGRESS_METER_NAME}' and priceType eq 'Consumption'"
    );
    let (vm_items, public_ip_items, os_disk_items, egress_items) = tokio::try_join!(
        query_retail_prices(&http, &vm_filter),
        query_retail_prices(&http, &public_ip_filter),
        query_retail_prices(&http, &os_disk_filter),
        query_retail_prices(&http, &egress_filter),
    )?;

    let build_unavailable_error = |component: &'static str| AzureError::PriceUnavailable {
        region: region.to_string(),
        vm_size: vm_size.to_string(),
        component,
    };
    let hourly_rate = select_linux_hourly_rate(&vm_items, capacity_mode)
        .ok_or_else(|| build_unavailable_error("Linux consumption rate"))?;
    let public_ip_hourly_rate = public_ip_items
        .first()
        .map(|item| item.retail_price)
        .ok_or_else(|| build_unavailable_error("public IP"))?;
    let os_disk_monthly_rate = os_disk_items
        .first()
        .map(|item| item.retail_price)
        .ok_or_else(|| build_unavailable_error("OS disk"))?;
    let egress_rate_per_gb = select_first_paid_tier(&egress_items)
        .ok_or_else(|| build_unavailable_error("internet egress"))?;

    let storage_gb = f64::from(OS_DISK_SIZE_GB);
    Ok(PricingInfo {
        hourly_rate,
        ip_hourly_rate: public_ip_hourly_rate * PUBLIC_IP_COUNT_PER_VM,
        egress_rate_per_gb,
        storage_gb,
        storage_rate_per_gb_month: os_disk_monthly_rate / storage_gb,
    })
}

pub async fn fetch_vm_hourly_rates(
    region: &str,
    vm_sizes: &[&str],
    capacity_mode: CapacityMode,
) -> Result<HashMap<String, f64>> {
    let http = HttpClient::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(AzureError::HttpClientBuild)?;

    let filters: Vec<String> = vm_sizes
        .chunks(VM_SIZES_PER_PRICE_QUERY)
        .map(|vm_size_chunk| build_vm_sizes_filter(region, vm_size_chunk))
        .collect();
    let item_chunks = try_join_all(
        filters
            .iter()
            .map(|filter| query_retail_prices(&http, filter)),
    )
    .await?;
    let items: Vec<RetailPriceItem> = item_chunks.into_iter().flatten().collect();
    Ok(group_linux_hourly_rates(&items, capacity_mode))
}

fn build_vm_sizes_filter(region: &str, vm_sizes: &[&str]) -> String {
    let size_conditions: Vec<String> = vm_sizes
        .iter()
        .map(|vm_size| format!("armSkuName eq '{vm_size}'"))
        .collect();
    format!(
        "serviceName eq 'Virtual Machines' and armRegionName eq '{region}' and priceType eq 'Consumption' and ({})",
        size_conditions.join(" or ")
    )
}

fn group_linux_hourly_rates(
    items: &[RetailPriceItem],
    capacity_mode: CapacityMode,
) -> HashMap<String, f64> {
    let mut items_by_vm_size: HashMap<&str, Vec<&RetailPriceItem>> = HashMap::new();
    for item in items {
        items_by_vm_size
            .entry(item.arm_sku_name.as_str())
            .or_default()
            .push(item);
    }
    items_by_vm_size
        .into_iter()
        .filter_map(|(vm_size, vm_size_items)| {
            let hourly_rate = select_linux_hourly_rate(vm_size_items, capacity_mode)?;
            Some((vm_size.to_string(), hourly_rate))
        })
        .collect()
}

fn select_linux_hourly_rate<'a>(
    items: impl IntoIterator<Item = &'a RetailPriceItem>,
    capacity_mode: CapacityMode,
) -> Option<f64> {
    let wants_spot = capacity_mode == CapacityMode::Spot;
    items
        .into_iter()
        .filter(|item| {
            !item.product_name.contains(WINDOWS_PRODUCT_MARKER)
                && !item.product_name.contains(CLOUD_SERVICES_PRODUCT_MARKER)
                && item.retail_price > 0.0
                && item.sku_name.contains(SPOT_SKU_MARKER) == wants_spot
                && !item.sku_name.contains(LOW_PRIORITY_SKU_MARKER)
                && item.unit_of_measure == HOURLY_UNIT_OF_MEASURE
        })
        .map(|item| item.retail_price)
        .reduce(f64::min)
}

fn select_first_paid_tier(items: &[RetailPriceItem]) -> Option<f64> {
    items
        .iter()
        .filter(|item| item.retail_price > 0.0)
        .min_by(|left, right| left.tier_minimum_units.total_cmp(&right.tier_minimum_units))
        .map(|item| item.retail_price)
}

async fn query_retail_prices(http: &HttpClient, filter: &str) -> Result<Vec<RetailPriceItem>> {
    let first_page_request = http.get(RETAIL_PRICES_URL).query(&[
        ("api-version", RETAIL_PRICES_API_VERSION),
        ("$filter", filter),
    ]);
    let mut page = fetch_retail_prices_page(first_page_request).await?;
    let mut items = Vec::new();
    loop {
        items.append(&mut page.items);
        match page.next_page_link.filter(|link| !link.is_empty()) {
            Some(next_page_link) => {
                page = fetch_retail_prices_page(http.get(next_page_link)).await?;
            }
            None => return Ok(items),
        }
    }
}

async fn fetch_retail_prices_page(page_request: RequestBuilder) -> Result<RetailPricesPage> {
    let request = ApiRequest::new(Method::GET, RETAIL_PRICES_URL);
    let response = page_request
        .send()
        .await
        .map_err(|source| request.transport(source))?;

    let status = response.status();
    if !status.is_success() {
        return Err(AzureError::RetailPricesRejected {
            status: status.as_u16(),
        });
    }

    let body = response
        .text()
        .await
        .map_err(|source| request.transport(source))?;
    from_str(&body).map_err(|source| request.invalid_json(source))
}

#[derive(Deserialize)]
struct RetailPricesPage {
    #[serde(rename = "Items", default)]
    items: Vec<RetailPriceItem>,
    #[serde(rename = "NextPageLink", default)]
    next_page_link: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RetailPriceItem {
    retail_price: f64,
    product_name: String,
    sku_name: String,
    unit_of_measure: String,
    #[serde(default)]
    arm_sku_name: String,
    #[serde(default)]
    tier_minimum_units: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_item(product_name: &str, sku_name: &str, retail_price: f64) -> RetailPriceItem {
        RetailPriceItem {
            retail_price,
            product_name: product_name.to_string(),
            sku_name: sku_name.to_string(),
            unit_of_measure: HOURLY_UNIT_OF_MEASURE.to_string(),
            arm_sku_name: "Standard_B2ats_v2".to_string(),
            tier_minimum_units: 0.0,
        }
    }

    fn build_basv2_items() -> Vec<RetailPriceItem> {
        vec![
            build_item("Virtual Machines Basv2 Series", "B2ats v2", 0.0094),
            build_item("Virtual Machines Basv2 Series", "B2ats v2 Spot", 0.00846),
            build_item(
                "Virtual Machines Basv2 Series",
                "B2ats v2 Low Priority",
                0.00744,
            ),
            build_item("Virtual Machines Basv2 Series Windows", "B2ats v2", 0.0198),
            build_item(
                "Virtual Machines Basv2 Series Windows",
                "B2ats v2 Spot",
                0.00213,
            ),
            build_item("Basv2 Series Cloud Services", "B2ats v2", 0.002),
        ]
    }

    #[test]
    fn the_on_demand_rate_ignores_spot_low_priority_and_windows_prices() {
        assert_eq!(
            select_linux_hourly_rate(&build_basv2_items(), CapacityMode::OnDemand),
            Some(0.0094)
        );
    }

    #[test]
    fn the_spot_rate_is_the_linux_spot_price() {
        assert_eq!(
            select_linux_hourly_rate(&build_basv2_items(), CapacityMode::Spot),
            Some(0.00846)
        );
    }

    #[test]
    fn rates_are_grouped_by_vm_size() {
        let mut items = build_basv2_items();
        items.push(RetailPriceItem {
            arm_sku_name: "Standard_F1als_v7".to_string(),
            ..build_item("Virtual Machines Falsv7 Series", "F1als v7", 0.071)
        });

        let hourly_rates = group_linux_hourly_rates(&items, CapacityMode::OnDemand);

        assert_eq!(hourly_rates.len(), 2);
        assert_eq!(hourly_rates.get("Standard_B2ats_v2"), Some(&0.0094));
        assert_eq!(hourly_rates.get("Standard_F1als_v7"), Some(&0.071));
    }

    #[test]
    fn the_price_filter_names_every_requested_size() {
        assert_eq!(
            build_vm_sizes_filter("westus", &["Standard_B2pts_v2", "Standard_F1als_v7"]),
            "serviceName eq 'Virtual Machines' and armRegionName eq 'westus' and priceType eq 'Consumption' and (armSkuName eq 'Standard_B2pts_v2' or armSkuName eq 'Standard_F1als_v7')"
        );
    }

    #[test]
    fn a_size_without_a_spot_price_has_no_spot_rate() {
        let items = vec![build_item("Virtual Machines BS Series", "B1s", 0.0104)];

        assert_eq!(select_linux_hourly_rate(&items, CapacityMode::Spot), None);
    }
}
