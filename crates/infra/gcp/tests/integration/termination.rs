use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CloudProvider, TerminateInstanceParams};
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;

use crate::support::{connect_provider, respond_to_compute};

#[tokio::test]
async fn deletes_the_server_in_its_zone() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "DELETE".to_string(),
            path: "/compute/v1/projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: String::new(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn succeeds_when_the_server_is_already_gone() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let outcome = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn fails_when_the_identifier_holds_no_zone() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "instance id byocvpn-0123456789ab is not in zone/name form"
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_nothing_when_the_identifier_holds_no_zone()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    drop(
        provider
            .terminate_instance(&TerminateInstanceParams {
                region: "europe-west9",
                instance_id: "byocvpn-0123456789ab",
            })
            .await,
    );

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_cloud_rejects_the_deletion()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.instances.delete failed");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_deletion_operation_ends_with_an_error() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED)"
    );
    Ok(())
}

#[tokio::test]
async fn describes_the_failure_without_internal_details_when_the_operation_ends_with_an_error()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.describe())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED)"
    );
    Ok(())
}

#[tokio::test]
async fn reports_every_error_of_the_operation_when_it_ends_with_several()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"},{"code":"RESOURCE_IN_USE","message":"The disk is in use"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED); The disk is in use (RESOURCE_IN_USE)"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_error_code_when_the_operation_error_has_no_message()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","error":{"errors":[{"code":"QUOTA_EXCEEDED"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: QUOTA_EXCEEDED"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_http_error_when_the_operation_gives_no_error_list()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":409,"httpErrorMessage":"CONFLICT"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: CONFLICT (HTTP 409)"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_http_status_when_the_operation_gives_nothing_else()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "DELETE",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-0123456789ab",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":409}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "europe-west9",
            instance_id: "europe-west9-a/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.instances.delete did not complete: HTTP 409"
    );
    Ok(())
}
