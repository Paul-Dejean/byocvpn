use std::{collections::HashMap, time::SystemTime};

use aws_sdk_ec2::{primitives::DateTime, types::InstanceType};
use aws_sdk_pricing::types::{Filter, FilterType};
use byocvpn_core::cloud_provider::{CapacityMode, PricingInfo};
use serde::Deserialize;

use crate::{
    client::AwsClient,
    error::{AwsError, Result},
};

const EC2_SERVICE_CODE: &str = "AmazonEC2";
const VPC_SERVICE_CODE: &str = "AmazonVPC";
const DATA_TRANSFER_SERVICE_CODE: &str = "AWSDataTransfer";
const CURRENCY_CODE: &str = "USD";

const ROOT_VOLUME_GB: f64 = 8.0;
const ROOT_VOLUME_API_NAME: &str = "gp3";
const PUBLIC_IPV4_USAGE_TYPE_FRAGMENT: &str = "PublicIPv4:InUseAddress";
const SPOT_PRODUCT_DESCRIPTION: &str = "Linux/UNIX";

pub async fn fetch_pricing(
    client: &AwsClient,
    region: &str,
    instance_type: &str,
    capacity_mode: CapacityMode,
) -> Result<PricingInfo> {
    let mut public_ip_filters = build_filters(&[("regionCode", region)])?;
    public_ip_filters.push(build_filter(
        FilterType::Contains,
        "usagetype",
        PUBLIC_IPV4_USAGE_TYPE_FRAGMENT,
    )?);
    let volume_filters = build_filters(&[
        ("regionCode", region),
        ("productFamily", "Storage"),
        ("volumeApiName", ROOT_VOLUME_API_NAME),
    ])?;
    let egress_filters = build_filters(&[
        ("fromRegionCode", region),
        ("transferType", "AWS Outbound"),
        ("toLocation", "External"),
    ])?;

    let (hourly_rate, ip_hourly_rate, storage_rate_per_gb_month, egress_rate_per_gb) = tokio::try_join!(
        fetch_instance_hourly_rate(client, region, instance_type, capacity_mode),
        fetch_first_paid_rate(client, VPC_SERVICE_CODE, public_ip_filters, "public IPv4"),
        fetch_first_paid_rate(client, EC2_SERVICE_CODE, volume_filters, "root volume"),
        fetch_first_paid_rate(
            client,
            DATA_TRANSFER_SERVICE_CODE,
            egress_filters,
            "internet egress"
        ),
    )?;

    Ok(PricingInfo {
        hourly_rate,
        ip_hourly_rate,
        egress_rate_per_gb,
        storage_gb: ROOT_VOLUME_GB,
        storage_rate_per_gb_month,
    })
}

async fn fetch_instance_hourly_rate(
    client: &AwsClient,
    region: &str,
    instance_type: &str,
    capacity_mode: CapacityMode,
) -> Result<f64> {
    match capacity_mode {
        CapacityMode::OnDemand => {
            let instance_filters = build_filters(&[
                ("regionCode", region),
                ("instanceType", instance_type),
                ("operatingSystem", "Linux"),
                ("tenancy", "Shared"),
                ("preInstalledSw", "NA"),
                ("capacitystatus", "Used"),
                ("licenseModel", "No License required"),
            ])?;
            fetch_first_paid_rate(client, EC2_SERVICE_CODE, instance_filters, "instance").await
        }
        CapacityMode::Spot => fetch_spot_hourly_rate(client, instance_type).await,
    }
}

async fn fetch_spot_hourly_rate(client: &AwsClient, instance_type: &str) -> Result<f64> {
    let response = client
        .ec2
        .describe_spot_price_history()
        .instance_types(InstanceType::from(instance_type))
        .product_descriptions(SPOT_PRODUCT_DESCRIPTION)
        .start_time(DateTime::from(SystemTime::now()))
        .send()
        .await?;

    select_highest_spot_price(
        response
            .spot_price_history()
            .iter()
            .filter_map(|zone_price| zone_price.spot_price()),
    )
    .ok_or_else(|| AwsError::PriceUnavailable {
        component: "spot instance".to_string(),
    })
}

fn select_highest_spot_price<'a>(zone_prices: impl Iterator<Item = &'a str>) -> Option<f64> {
    zone_prices
        .filter_map(|zone_price| zone_price.parse::<f64>().ok())
        .reduce(f64::max)
}

async fn fetch_first_paid_rate(
    client: &AwsClient,
    service_code: &str,
    filters: Vec<Filter>,
    component: &str,
) -> Result<f64> {
    let response = client
        .pricing
        .get_products()
        .service_code(service_code)
        .set_filters(Some(filters))
        .send()
        .await?;

    response
        .price_list()
        .iter()
        .filter_map(|price_list_json| serde_json::from_str::<PriceListEntry>(price_list_json).ok())
        .flat_map(|entry| entry.terms.on_demand.into_values())
        .flat_map(|offer| offer.price_dimensions.into_values())
        .filter_map(|dimension| {
            let price = dimension
                .price_per_unit
                .get(CURRENCY_CODE)?
                .parse::<f64>()
                .ok()?;
            let begin_range = dimension.begin_range.parse::<f64>().unwrap_or(0.0);
            (price > 0.0).then_some((begin_range, price))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, price)| price)
        .ok_or_else(|| AwsError::PriceUnavailable {
            component: component.to_string(),
        })
}

fn build_filters(fields: &[(&str, &str)]) -> Result<Vec<Filter>> {
    fields
        .iter()
        .map(|(field, value)| build_filter(FilterType::TermMatch, field, value))
        .collect()
}

fn build_filter(filter_type: FilterType, field: &str, value: &str) -> Result<Filter> {
    Ok(Filter::builder()
        .r#type(filter_type)
        .field(field)
        .value(value)
        .build()?)
}

#[derive(Deserialize)]
struct PriceListEntry {
    terms: Terms,
}

#[derive(Deserialize)]
struct Terms {
    #[serde(rename = "OnDemand", default)]
    on_demand: HashMap<String, OfferTerm>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OfferTerm {
    #[serde(default)]
    price_dimensions: HashMap<String, PriceDimension>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PriceDimension {
    #[serde(default)]
    begin_range: String,
    #[serde(default)]
    price_per_unit: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spot_rate_is_the_dearest_zone_so_the_estimate_never_runs_low() {
        assert_eq!(
            select_highest_spot_price(["0.0031", "0.0044", "0.0038"].into_iter()),
            Some(0.0044)
        );
    }

    #[test]
    fn unreadable_spot_prices_are_skipped() {
        assert_eq!(
            select_highest_spot_price(["not a price", "0.0031"].into_iter()),
            Some(0.0031)
        );
        assert_eq!(select_highest_spot_price(Vec::new().into_iter()), None);
    }
}
