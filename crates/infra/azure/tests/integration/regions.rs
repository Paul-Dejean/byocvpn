use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, Region},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn lists_the_recommended_regions_with_their_continent() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        r#"{"value":[{"name":"westeurope","metadata":{"regionCategory":"Recommended"}},{"name":"japaneast","metadata":{"regionCategory":"Recommended"}},{"name":"eastus2","metadata":{"regionCategory":"Recommended"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [
            Region {
                name: "westeurope".to_string(),
                country: "Europe".to_string(),
            },
            Region {
                name: "japaneast".to_string(),
                country: "Asia Pacific".to_string(),
            },
            Region {
                name: "eastus2".to_string(),
                country: "North America".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_region_that_is_not_recommended() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        r#"{"value":[{"name":"westeurope","metadata":{"regionCategory":"Recommended"}},{"name":"germanynorth","metadata":{"regionCategory":"Other"}},{"name":"europe","metadata":{}},{"name":"global"}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [Region {
            name: "westeurope".to_string(),
            country: "Europe".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn places_a_region_in_the_other_continent_when_its_name_is_not_recognised()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        r#"{"value":[{"name":"moonbase","metadata":{"regionCategory":"Recommended"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [Region {
            name: "moonbase".to_string(),
            country: "Other".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_no_region_when_the_cloud_returns_no_list() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(regions, []);
    Ok(())
}

#[tokio::test]
async fn reports_the_code_and_message_of_the_cloud_when_a_request_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        403,
        r#"{"error":{"code":"AuthorizationFailed","message":"The client does not have authorization to perform action."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/subscriptions/sub-1/locations?api-version=2022-12-01 rejected with HTTP 403 AuthorizationFailed: The client does not have authorization to perform action."
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_error_code_of_the_cloud_when_a_request_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        400,
        r#"{"error":{"code":"ExpiredAuthenticationToken","message":"The access token expiry is in the past."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authentication));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_when_the_cloud_gives_no_error_code()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        429,
        "slow down",
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn reports_the_raw_answer_when_the_rejection_is_not_json() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        502,
        "bad gateway",
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/subscriptions/sub-1/locations?api-version=2022-12-01 rejected with HTTP 502 no error code: bad gateway"
    );
    Ok(())
}

#[tokio::test]
async fn reads_the_error_code_from_the_details_when_the_error_itself_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        409,
        r#"{"error":{"message":"The request failed.","details":[{"code":"QuotaExceeded","message":"Core quota reached."}]}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn fails_when_the_answer_is_not_valid_json() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        "<html>",
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/subscriptions/sub-1/locations?api-version=2022-12-01 returned a body that is not valid JSON"
    );
    Ok(())
}
