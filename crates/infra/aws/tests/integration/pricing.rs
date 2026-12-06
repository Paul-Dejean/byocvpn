use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProvider, PricingInfo},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{build_provider, decode_form, select_fields};

#[tokio::test]
async fn prices_an_on_demand_server_from_the_price_list() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"instanceType""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.5\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.5,
            ip_hourly_rate: 0.25,
            egress_rate_per_gb: 0.75,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.125,
        }
    );
    Ok(())
}

#[tokio::test]
async fn prices_a_spot_server_at_the_dearest_zone_of_the_region() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSpotPriceHistory&",
        200,
        "<DescribeSpotPriceHistoryResponse><spotPriceHistorySet><item><spotPrice>0.125</spotPrice></item><item><spotPrice>0.375</spotPrice></item></spotPriceHistorySet></DescribeSpotPriceHistoryResponse>",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::Spot)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.375,
            ip_hourly_rate: 0.25,
            egress_rate_per_gb: 0.75,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.125,
        }
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_the_linux_spot_prices_of_the_server_type() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSpotPriceHistory&",
        200,
        "<DescribeSpotPriceHistoryResponse><spotPriceHistorySet><item><spotPrice>0.125</spotPrice></item><item><spotPrice>0.375</spotPrice></item></spotPriceHistorySet></DescribeSpotPriceHistoryResponse>",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::Spot)
        .await?;

    // Then
    let requests =
        server.requests_received_with_body_containing("Action=DescribeSpotPriceHistory&");
    let form = decode_form(&requests.first().ok_or("no spot price request")?.body);
    assert_eq!(
        select_fields(&form, &["InstanceType.", "ProductDescription."]),
        ["InstanceType.1=t3.micro", "ProductDescription.1=Linux/UNIX",]
    );
    Ok(())
}

#[tokio::test]
async fn skips_the_free_tier_when_a_price_has_several_tiers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"instanceType""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.5\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"free\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.0000000000\\\"}},\\\"next\\\":{\\\"beginRange\\\":\\\"10240\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.5\\\"}},\\\"first\\\":{\\\"beginRange\\\":\\\"1\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 0.5,
            ip_hourly_rate: 0.25,
            egress_rate_per_gb: 0.75,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.125,
        }
    );
    Ok(())
}

#[tokio::test]
async fn asks_the_price_list_for_a_shared_linux_server_of_that_type_in_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"instanceType""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.5\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing(r#""Field":"instanceType""#);
    let body: Value = from_str(&requests.first().ok_or("no instance price request")?.body)?;
    assert_eq!(
        body,
        json!({
            "ServiceCode": "AmazonEC2",
            "Filters": [
                {"Type": "TERM_MATCH", "Field": "regionCode", "Value": "eu-west-3"},
                {"Type": "TERM_MATCH", "Field": "instanceType", "Value": "t3.micro"},
                {"Type": "TERM_MATCH", "Field": "operatingSystem", "Value": "Linux"},
                {"Type": "TERM_MATCH", "Field": "tenancy", "Value": "Shared"},
                {"Type": "TERM_MATCH", "Field": "preInstalledSw", "Value": "NA"},
                {"Type": "TERM_MATCH", "Field": "capacitystatus", "Value": "Used"},
                {"Type": "TERM_MATCH", "Field": "licenseModel", "Value": "No License required"}
            ]
        })
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_price_list_has_no_price_for_the_server() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"instanceType""#,
        200,
        r#"{"PriceList":[]}"#,
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "no USD price found for instance");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_server_is_only_priced_in_another_currency()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"instanceType""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"CNY\\\":\\\"3.5\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "no USD price found for instance");
    Ok(())
}

#[tokio::test]
async fn fails_when_no_zone_reports_a_spot_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSpotPriceHistory&",
        200,
        "<DescribeSpotPriceHistoryResponse><spotPriceHistorySet/></DescribeSpotPriceHistoryResponse>",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""Field":"volumeApiName""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.125\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AmazonVPC""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.25\\\"}}}}}}}\"]}",
    );
    server.respond_when_body_contains(
        "POST /pricing.us-east-1/",
        r#""ServiceCode":"AWSDataTransfer""#,
        200,
        "{\"PriceList\":[\"{\\\"terms\\\":{\\\"OnDemand\\\":{\\\"offer\\\":{\\\"priceDimensions\\\":{\\\"rate\\\":{\\\"beginRange\\\":\\\"0\\\",\\\"pricePerUnit\\\":{\\\"USD\\\":\\\"0.75\\\"}}}}}}}\"]}",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::Spot)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "no USD price found for spot instance");
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_price_list_is_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /pricing.us-east-1/",
        400,
        r#"{"__type":"AccessDeniedException","message":"User is not authorized to perform pricing:GetProducts"}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "pricing:GetProducts rejected with AccessDeniedException: User is not authorized to perform pricing:GetProducts"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_an_authorization_problem_when_the_price_list_is_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /pricing.us-east-1/",
        400,
        r#"{"__type":"AccessDeniedException","message":"User is not authorized to perform pricing:GetProducts"}"#,
    );
    let provider = build_provider(&server);

    // When
    let kind = provider
        .fetch_pricing("eu-west-3", "t3.micro", CapacityMode::OnDemand)
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authorization));
    Ok(())
}
