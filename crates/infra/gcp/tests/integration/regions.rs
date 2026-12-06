use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, Region},
    error::ErrorKind,
};
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;

use crate::support::{connect_provider, respond_to_compute, script_enabled_api};

#[tokio::test]
async fn lists_the_regions_that_are_up_with_their_continent() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        200,
        r#"{"items":[{"name":"europe-west9","status":"UP"},{"name":"asia-east1","status":"UP"},{"name":"us-east1","status":"DOWN"},{"name":"southamerica-east1","status":"UP"}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [
            Region {
                name: "europe-west9".to_string(),
                country: "Europe".to_string(),
            },
            Region {
                name: "asia-east1".to_string(),
                country: "Asia Pacific".to_string(),
            },
            Region {
                name: "southamerica-east1".to_string(),
                country: "South America".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn places_a_region_in_the_other_continent_when_its_prefix_is_not_recognised()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        200,
        r#"{"items":[{"name":"antarctica-south1","status":"UP"}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [Region {
            name: "antarctica-south1".to_string(),
            country: "Other".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn enables_the_compute_api_when_it_is_disabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        200,
        r#"{"items":[]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.get_regions().await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path:
                "/serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable"
                    .to_string(),
            body: "{}".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn enables_no_api_when_the_compute_api_is_already_enabled() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        200,
        r#"{"items":[]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.get_regions().await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_enabling_the_api_returns_no_operation() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        "{}",
    );
    let provider = connect_provider(&server).await?;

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
        "enabling compute.googleapis.com returned no operation name"
    );
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_cloud_rejects_the_listing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.regions.list failed");
    Ok(())
}

#[tokio::test]
async fn describes_the_reason_given_by_the_cloud_when_the_listing_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let description = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.describe());

    // Then
    assert_eq!(
        description,
        "compute.regions.list failed: the service reports an error with code PERMISSION_DENIED described as: Required permission is missing"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_an_authorization_problem_when_permission_is_denied()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authorization));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_a_quota_problem_when_the_cloud_reports_exhaustion()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        429,
        r#"{"error":{"code":429,"message":"Rate limit","status":"RESOURCE_EXHAUSTED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_transient_when_the_cloud_has_an_internal_error()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions",
        500,
        "internal error",
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Transient));
    Ok(())
}

#[tokio::test]
async fn reports_the_message_of_the_cloud_when_the_api_check_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        403,
        r#"{"error":{"code":403,"message":"Service Usage API has not been used in this project","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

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
        "GET http://cloud/serviceusage/v1/projects/example-project/services/compute.googleapis.com rejected with HTTP 403: Service Usage API has not been used in this project"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_raw_answer_when_the_rejection_is_not_json() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        502,
        "bad gateway",
    );
    let provider = connect_provider(&server).await?;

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
        "GET http://cloud/serviceusage/v1/projects/example-project/services/compute.googleapis.com rejected with HTTP 502: bad gateway"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_status_of_the_cloud_when_the_api_check_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        400,
        r#"{"error":{"code":400,"message":"Quota","status":"RESOURCE_EXHAUSTED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_first_reason_when_the_cloud_gives_no_status()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        400,
        r#"{"error":{"code":400,"message":"Slow down","errors":[{"reason":"rateLimitExceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_when_the_cloud_gives_no_code()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        401,
        "who are you",
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authentication));
    Ok(())
}
