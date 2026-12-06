use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, Region},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn lists_each_region_with_its_continent() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        200,
        r#"[{"name":"eu-paris-1","key":"CDG"},{"name":"ap-tokyo-1","key":"NRT"},{"name":"us-ashburn-1","key":"IAD"}]"#,
    );
    let provider = build_provider(&server);

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [
            Region {
                name: "eu-paris-1".to_string(),
                country: "Europe".to_string(),
            },
            Region {
                name: "ap-tokyo-1".to_string(),
                country: "Asia Pacific".to_string(),
            },
            Region {
                name: "us-ashburn-1".to_string(),
                country: "North America".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn places_a_region_in_an_unknown_continent_when_its_prefix_is_not_recognised()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        200,
        r#"[{"name":"zz-newplace-1","key":"NEW"}]"#,
    );
    let provider = build_provider(&server);

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [Region {
            name: "zz-newplace-1".to_string(),
            country: "Unknown".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn signs_each_request_with_the_key_of_the_credentials() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /identity.eu-frankfurt-1/20160918/regions", 200, "[]");
    let provider = build_provider(&server);

    // When
    provider.get_regions().await?;

    // Then
    assert_eq!(
        server
            .header_values_received("authorization")
            .iter()
            .map(|value| value.split(",signature=").next())
            .collect::<Vec<Option<&str>>>(),
        [Some(
            r#"Signature version="1",keyId="ocid1.tenancy.oc1..example/ocid1.user.oc1..example/aa:bb:cc:dd",algorithm="rsa-sha256",headers="(request-target) host date""#
        )]
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_message_of_the_cloud_when_listing_regions_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        401,
        r#"{"code":"NotAuthenticated","message":"The required information to complete authentication was not provided."}"#,
    );
    let provider = build_provider(&server);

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
        "GET http://cloud/identity.eu-frankfurt-1/20160918/regions rejected with HTTP 401: The required information to complete authentication was not provided."
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_error_code_of_the_cloud_when_a_request_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        400,
        r#"{"code":"LimitExceeded","message":"You have reached your service limit."}"#,
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_when_the_cloud_gives_no_error_code()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        503,
        "upstream unavailable",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Transient));
    Ok(())
}

#[tokio::test]
async fn reports_the_raw_answer_when_the_rejection_is_not_json() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        503,
        "upstream unavailable",
    );
    let provider = build_provider(&server);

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
        "GET http://cloud/identity.eu-frankfurt-1/20160918/regions rejected with HTTP 503: upstream unavailable"
    );
    Ok(())
}
