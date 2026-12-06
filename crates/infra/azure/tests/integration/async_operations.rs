use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{CloudProvider, TerminateInstanceParams};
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
