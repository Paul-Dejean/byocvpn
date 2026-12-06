use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{connect_provider, respond_to_compute, script_existing_subnet};

#[tokio::test]
async fn creates_a_dual_stack_subnet_in_the_first_free_range_when_the_region_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"name":"byocvpn-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/subnetworks",
        200,
        r#"{"items":{}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/regions/europe-west9/subnetworks",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "description": "byocvpn WireGuard subnet",
            "ipCidrRange": "10.0.0.0/20",
            "ipv6AccessType": "EXTERNAL",
            "name": "byocvpn-subnet",
            "network": "https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-vpc",
            "privateIpGoogleAccess": false,
            "region": "https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9",
            "stackType": "IPV4_IPV6"
        })
    );
    Ok(())
}

#[tokio::test]
async fn skips_the_ranges_used_by_other_subnets_of_the_project() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"name":"byocvpn-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/subnetworks",
        200,
        r#"{"items":{"regions/us-east1":{"subnetworks":[{"ipCidrRange":"10.0.0.0/20"},{"ipCidrRange":"10.0.16.0/20"}]},"regions/asia-east1":{"warning":{"code":"NO_RESULTS_ON_PAGE"}}}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/regions/europe-west9/subnetworks",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(body.get("ipCidrRange"), Some(&json!("10.0.32.0/20")));
    Ok(())
}

#[tokio::test]
async fn creates_no_subnet_when_the_region_already_has_a_dual_stack_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("POST"),
            server.requests_received_with_method("PATCH")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn upgrades_the_subnet_to_dual_stack_when_it_only_has_ipv4()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"fingerprint":"abcd1234","name":"byocvpn-subnet","stackType":"IPV4_ONLY","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet"}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PATCH"),
        [ReceivedRequest {
            method: "PATCH".to_string(),
            path: "/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"fingerprint":"abcd1234","ipv6AccessType":"EXTERNAL","stackType":"IPV4_IPV6"}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_subnet_has_no_link() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"name":"byocvpn-subnet","stackType":"IPV4_IPV6"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "subnet is missing selfLink");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_creation_operation_ends_with_an_error() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/subnetworks",
        200,
        r#"{"items":{}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/regions/europe-west9/subnetworks",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.subnetworks.create did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED)"
    );
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_subnet_lookup_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.subnetworks.get failed");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_another_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_enable_region_step("setup_vpc", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "gcp has no job step with id setup_vpc");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_enable_region_step("reticulate_splines", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "gcp has no job step with id reticulate_splines");
    Ok(())
}
