use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CapacityMode, CloudProvider, PricingInfo};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn prices_the_server_from_the_linux_rate_two_addresses_the_disk_and_the_first_paid_egress_tier()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.125,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Spot","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.0625,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Low Priority","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let pricing = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.5,
            ip_hourly_rate: 0.5,
            egress_rate_per_gb: 0.25,
            storage_gb: 30.0,
            storage_rate_per_gb_month: 0.25,
        }
    );
    Ok(())
}

#[tokio::test]
async fn prices_the_server_at_the_spot_rate_when_it_is_a_spot_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.125,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Spot","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.0625,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Low Priority","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let pricing = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::Spot)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.125,
            ip_hourly_rate: 0.5,
            egress_rate_per_gb: 0.25,
            storage_gb: 30.0,
            storage_rate_per_gb_month: 0.25,
        }
    );
    Ok(())
}

#[tokio::test]
async fn reads_the_next_page_when_the_price_list_is_paged() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        &format!(
            r#"{{"Items":[{{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}}],"NextPageLink":"{}/api/retail/prices?page=2"}}"#,
            server.get_url()
        ),
    );
    server.respond(
        "GET /api/retail/prices?page=2",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}],"NextPageLink":null}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let pricing = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.5,
            ip_hourly_rate: 0.5,
            egress_rate_per_gb: 0.25,
            storage_gb: 30.0,
            storage_rate_per_gb_month: 0.25,
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_size_has_no_linux_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no retail price for the Linux consumption rate of Standard_B2ats_v2 in westeurope"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_public_address_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.125,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Spot","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.0625,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Low Priority","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no retail price for the public IP of Standard_B2ats_v2 in westeurope"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_disk_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.125,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Spot","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.0625,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Low Priority","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no retail price for the OS disk of Standard_B2ats_v2 in westeurope"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_egress_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.125,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Spot","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.0625,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2 Low Priority","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"},{"retailPrice":0.75,"productName":"Virtual Machines Basv2 Series Windows","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no retail price for the internet egress of Standard_B2ats_v2 in westeurope"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_size_has_no_spot_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Basv2 Series","skuName":"B2ats v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::Spot)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "no retail price for the Linux consumption rate of Standard_B2ats_v2 in westeurope"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_price_list_rejects_a_query() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+armSkuName+eq+%27Standard_B2ats_v2%27+and+priceType+eq+%27Consumption%27",
        429,
        "too many requests",
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Network%27+and+armRegionName+eq+%27westeurope%27+and+meterName+eq+%27Standard+IPv4+Static+Public+IP%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.25,"productName":"IP Addresses","skuName":"Standard","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Storage%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Premium+SSD+Managed+Disks%27+and+skuName+eq+%27P4+LRS%27+and+meterName+eq+%27P4+LRS+Disk%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":7.5,"productName":"Premium SSD Managed Disks","skuName":"P4 LRS","unitOfMeasure":"1/Month","armSkuName":"Standard_B2ats_v2"}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Bandwidth%27+and+armRegionName+eq+%27westeurope%27+and+productName+eq+%27Rtn+Preference%3A+MGN%27+and+meterName+eq+%27Standard+Data+Transfer+Out%27+and+priceType+eq+%27Consumption%27",
        200,
        r#"{"Items":[{"retailPrice":0.0,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":0.0},{"retailPrice":0.25,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":100.0},{"retailPrice":0.125,"productName":"Rtn Preference: MGN","skuName":"Standard","unitOfMeasure":"1 GB","armSkuName":"Standard_B2ats_v2","tierMinimumUnits":10000.0}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .fetch_pricing("westeurope", "Standard_B2ats_v2", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "retail prices API returned HTTP 429");
    Ok(())
}
