use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CapacityMode, CloudProvider, PricingInfo};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::connect_provider;

#[tokio::test]
async fn prices_a_quarter_core_and_one_gigabyte_from_the_billing_catalog()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 0.75,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn prices_two_gigabytes_and_half_a_core_when_the_machine_is_small()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-small", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.75,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 0.75,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_spot_prices_when_the_server_is_spot() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]},{"description":"Spot Preemptible E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"Preemptible"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"Spot Preemptible E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"Preemptible"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"External IP Charge on a Spot Preemptible VM","category":{"resourceGroup":"IpAddress","usageType":"Preemptible"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::Spot)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.1875,
            ip_hourly_rate: 0.0625,
            egress_rate_per_gb: 0.75,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn ignores_the_prices_of_other_regions() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Iowa","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["us-central1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"9","nanos":0}}]}}]},{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 0.75,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn reads_the_rest_of_the_catalog_when_it_spans_several_pages()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]}],"nextPageToken":"page-2"}"#,
    );
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=page-2",
        200,
        r#"{"skus":[{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 0.75,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn adds_whole_units_to_the_nanos_of_a_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"1","nanos":500000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 1.5,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_first_tier_that_is_not_free_when_a_price_has_tiers()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"startUsageAmount":0,"unitPrice":{"currencyCode":"USD","units":"0","nanos":0}},{"startUsageAmount":1024,"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}},{"startUsageAmount":1,"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 0.5,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_egress_price_towards_apac_when_the_region_is_asia_east1()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Taiwan","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["asia-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Taiwan","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["asia-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Taiwan","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["asia-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Taiwan to China","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["asia-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"9","nanos":0}}]}}]},{"description":"Network Internet Egress from Taiwan to APAC","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["asia-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"2","nanos":0}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("asia-east1", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 2.0,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_egress_price_towards_americas_when_the_region_is_us_east1()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in South Carolina","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["us-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in South Carolina","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["us-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in South Carolina","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["us-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from South Carolina to China","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["us-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"9","nanos":0}}]}}]},{"description":"Network Internet Egress from South Carolina to Americas","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["us-east1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"2","nanos":0}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("us-east1", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 2.0,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_egress_price_towards_emea_when_the_region_is_me_west1()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Tel Aviv","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["me-west1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Tel Aviv","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["me-west1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Tel Aviv","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["me-west1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Tel Aviv to China","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["me-west1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"9","nanos":0}}]}}]},{"description":"Network Internet Egress from Tel Aviv to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["me-west1"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"2","nanos":0}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let pricing = provider
        .fetch_pricing("me-west1", "e2-micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.125,
            egress_rate_per_gb: 2.0,
            storage_gb: 10.0,
            storage_rate_per_gb_month: 0.0625,
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_machine_type_has_no_known_shape() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "n2-standard-2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for n2-standard-2 in europe-west9: machine type has no known shape"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_has_no_core_price_for_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no E2 core price"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_has_no_memory_price_for_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no E2 memory price"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_has_no_external_address_price_for_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no external IP price"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_has_no_boot_disk_price_for_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no boot disk price"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_has_no_internet_egress_price_for_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no internet egress price"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_only_price_is_not_in_dollars() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        r#"{"skus":[{"description":"E2 Instance Core running in Paris","category":{"resourceGroup":"CPU","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"EUR","units":"0","nanos":500000000}}]}}]},{"description":"E2 Instance Ram running in Paris","category":{"resourceGroup":"RAM","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":250000000}}]}}]},{"description":"External IP Charge on a Standard VM","category":{"resourceGroup":"IpAddress","usageType":"OnDemand"},"serviceRegions":["global"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":125000000}}]}}]},{"description":"Storage PD Capacity in Paris","category":{"resourceGroup":"PDStandard","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":62500000}}]}}]},{"description":"Network Internet Egress from Paris to EMEA","category":{"resourceGroup":"PremiumInternetEgress","usageType":"OnDemand"},"serviceRegions":["europe-west9"],"pricingInfo":[{"pricingExpression":{"tieredRates":[{"unitPrice":{"currencyCode":"USD","units":"0","nanos":750000000}}]}}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no price found for e2-micro in europe-west9: no E2 core price"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_message_of_the_cloud_when_the_catalog_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        403,
        r#"{"error":{"code":403,"message":"Cloud Billing API has not been used in this project","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken= rejected with HTTP 403: Cloud Billing API has not been used in this project"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_catalog_is_not_json() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken=",
        200,
        "<html>",
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .fetch_pricing("europe-west9", "e2-micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/cloudbilling/v1/services/6F81-5844-456A/skus?pageSize=5000&pageToken= returned a body that is not valid JSON"
    );
    Ok(())
}
