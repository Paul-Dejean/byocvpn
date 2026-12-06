use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, TerminateInstanceParams},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn waits_for_the_operation_the_cloud_announces_when_a_creation_is_asynchronous()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond("GET /operations/create-1", 200, r#"{"status":"Succeeded"}"#);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .last()
            .map(|request| request.path.as_str()),
        Some("/operations/create-1")
    );
    Ok(())
}

#[tokio::test]
async fn follows_the_location_header_when_the_cloud_announces_the_operation_there()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Location",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond("GET /operations/create-1", 200, r#"{"status":"Succeeded"}"#);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .last()
            .map(|request| request.path.as_str()),
        Some("/operations/create-1")
    );
    Ok(())
}

#[tokio::test]
async fn waits_for_the_virtual_machine_to_be_deleted_before_it_deletes_its_network_interface()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_with_header(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        202,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/delete-1", server.get_url()),
        ),
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01",
        200,
        "",
    );
    server.respond("GET /operations/delete-1", 200, r#"{"status":"Succeeded"}"#);
    let provider = build_provider(&server)?;

    // When
    provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
        })
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .take(3)
            .map(|request| format!("{} {}", request.method, request.path))
            .collect::<Vec<String>>(),
        [
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
            "GET /operations/delete-1",
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_reason_of_the_cloud_when_the_operation_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/create-1",
        200,
        r#"{"status":"Failed","error":{"code":"DeploymentFailed","message":"The subscription is disabled."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "ARM operation rejected: The subscription is disabled. (http://cloud/operations/create-1)"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_a_failed_operation_as_a_cloud_failure() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/create-1",
        200,
        r#"{"status":"Failed","error":{"message":"The subscription is disabled."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Cloud));
    Ok(())
}

#[tokio::test]
async fn fails_with_an_unknown_reason_when_the_operation_was_canceled_without_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond("GET /operations/create-1", 200, r#"{"status":"Canceled"}"#);
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "ARM operation rejected: unknown error (http://cloud/operations/create-1)"
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_the_state_of_the_operation_once_when_it_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond("GET /operations/create-1", 200, r#"{"status":"Failed"}"#);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .run_enable_region_step("region_resource_group", "westeurope")
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .filter(|request| request.path == "/operations/create-1")
            .count(),
        1
    );
    Ok(())
}

#[tokio::test]
async fn fails_at_once_when_the_state_of_the_operation_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/create-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/create-1",
        403,
        r#"{"error":{"code":"AuthorizationFailed","message":"Not allowed to read operations."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/operations/create-1 rejected with HTTP 403 AuthorizationFailed: Not allowed to read operations."
    );
    Ok(())
}

#[tokio::test]
async fn fails_the_termination_with_the_reason_of_the_cloud_when_deleting_the_virtual_machine_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_with_header(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        202,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/delete-1", server.get_url()),
        ),
        "",
    );
    server.respond(
        "GET /operations/delete-1",
        200,
        r#"{"status":"Failed","error":{"message":"The virtual machine is locked."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "ARM operation rejected: The virtual machine is locked. (http://cloud/operations/delete-1)"
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_network_interface_when_deleting_the_virtual_machine_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_with_header(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        202,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/delete-1", server.get_url()),
        ),
        "",
    );
    server.respond(
        "GET /operations/delete-1",
        200,
        r#"{"status":"Failed","error":{"message":"The virtual machine is locked."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .terminate_instance(&TerminateInstanceParams {
                region: "westeurope",
                instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
            })
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01"
        ]
    );
    Ok(())
}
