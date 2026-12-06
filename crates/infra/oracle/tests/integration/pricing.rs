use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CapacityMode, CloudProvider, PricingInfo};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn prices_the_server_from_the_public_price_list() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B88327",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.75}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-paris-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 2.0,
            ip_hourly_rate: 0.0,
            egress_rate_per_gb: 0.75,
            storage_gb: 50.0,
            storage_rate_per_gb_month: 0.75,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_asia_pacific_egress_price_when_the_region_is_in_asia()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93455",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":1.5}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("ap-tokyo-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 2.0,
            ip_hourly_rate: 0.0,
            egress_rate_per_gb: 1.5,
            storage_gb: 50.0,
            storage_rate_per_gb_month: 0.75,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_middle_east_egress_price_when_the_region_is_in_the_middle_east()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93456",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":2.5}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("me-dubai-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 2.0,
            ip_hourly_rate: 0.0,
            egress_rate_per_gb: 2.5,
            storage_gb: 50.0,
            storage_rate_per_gb_month: 0.75,
        }
    );
    Ok(())
}

#[tokio::test]
async fn uses_the_highest_tier_when_a_part_has_several_pay_as_you_go_prices()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B88327",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0},{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-paris-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 2.0,
            ip_hourly_rate: 0.0,
            egress_rate_per_gb: 0.25,
            storage_gb: 50.0,
            storage_rate_per_gb_month: 0.75,
        }
    );
    Ok(())
}

#[tokio::test]
async fn ignores_the_prices_of_other_billing_models() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B88327",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.75},{"model":"MONTHLY_COMMIT","value":9.5}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let pricing = provider
        .fetch_pricing("eu-paris-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await?;

    // Then
    assert_eq!(
        pricing,
        PricingInfo {
            hourly_rate: 2.0,
            ip_hourly_rate: 0.0,
            egress_rate_per_gb: 0.75,
            storage_gb: 50.0,
            storage_rate_per_gb_month: 0.75,
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_shape_has_no_known_price() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-paris-1", "VM.Standard3.Flex", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "shape VM.Standard3.Flex has no known part numbers");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_price_list_rejects_a_part() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B88327",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.75}]}]}]}"#,
    );
    server.respond("GET /price-list/?partNumber=B93297", 503, "unavailable");
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-paris-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "price list returned HTTP 503 for part B93297");
    Ok(())
}

#[tokio::test]
async fn fails_when_a_part_has_no_pay_as_you_go_price_in_dollars()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /price-list/?partNumber=B93298",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.25}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91961",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.125}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B91962",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.0625}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B88327",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"USD","prices":[{"model":"PAY_AS_YOU_GO","value":0.75}]}]}]}"#,
    );
    server.respond(
        "GET /price-list/?partNumber=B93297",
        200,
        r#"{"items":[{"currencyCodeLocalizations":[{"currencyCode":"EUR","prices":[{"model":"PAY_AS_YOU_GO","value":0.5}]}]}]}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .fetch_pricing("eu-paris-1", "VM.Standard.A1.Flex", CapacityMode::OnDemand)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "no pay-as-you-go USD price found for part B93297");
    Ok(())
}
