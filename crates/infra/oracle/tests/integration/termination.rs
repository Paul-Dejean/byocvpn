use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CloudProvider, TerminateInstanceParams};
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn deletes_the_server_and_its_boot_volume() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server?preserveBootVolume=false",
        204,
        "",
    );
    let provider = build_provider(&server);

    // When
    provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-paris-1",
            instance_id: "ocid1.instance.oc1..server",
        })
        .await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "DELETE".to_string(),
            path: "/iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server?preserveBootVolume=false".to_string(),
            body: String::new(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn succeeds_when_the_server_is_already_gone() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server?preserveBootVolume=false",
        404,
        r#"{"code":"NotAuthorizedOrNotFound","message":"instance not found"}"#,
    );
    let provider = build_provider(&server);

    // When
    let outcome = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-paris-1",
            instance_id: "ocid1.instance.oc1..server",
        })
        .await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_deletion_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server?preserveBootVolume=false",
        409,
        r#"{"code":"IncorrectState","message":"The instance is being moved"}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-paris-1",
            instance_id: "ocid1.instance.oc1..server",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "DELETE http://cloud/iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server?preserveBootVolume=false rejected with HTTP 409: The instance is being moved"
    );
    Ok(())
}
