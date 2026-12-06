use std::{collections::BTreeSet, error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, TerminateInstanceParams},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn deletes_the_virtual_machine_then_its_network_interface_and_addresses()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        200,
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
            .map(|request| format!("{} {}", request.method, request.path))
            .collect::<BTreeSet<String>>(),
        BTreeSet::from([
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01".to_string(),
        ])
    );
    Ok(())
}

#[tokio::test]
async fn deletes_the_virtual_machine_before_its_network_interface()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        200,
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
            .take(2)
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn fails_naming_what_is_left_when_the_network_interface_and_an_address_cannot_be_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01",
        200,
        "",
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
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "server byocvpn-0123456789ab was deleted but these resources were left behind: byocvpn-0123456789ab-nic, byocvpn-0123456789ab-pip4"
    );
    Ok(())
}

#[tokio::test]
async fn can_be_retried_when_the_network_interface_and_addresses_could_not_be_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01",
        200,
        "",
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Transient));
    Ok(())
}

#[tokio::test]
async fn succeeds_when_the_network_interface_and_addresses_are_already_gone()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let outcome = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
        })
        .await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn reports_the_virtual_machine_as_not_found_when_it_is_already_gone()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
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
    let provider = build_provider(&server)?;

    // When
    let kind = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-westeurope/byocvpn-0123456789ab",
        })
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::NotFound));
    Ok(())
}

#[tokio::test]
async fn deletes_the_network_interface_and_addresses_when_the_virtual_machine_is_already_gone()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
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
            .collect::<BTreeSet<&str>>(),
        BTreeSet::from([
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-0123456789ab-nic?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip4?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-0123456789ab-pip6?api-version=2024-05-01",
        ])
    );
    Ok(())
}

#[tokio::test]
async fn fails_naming_what_is_left_when_the_virtual_machine_is_already_gone_and_an_address_cannot_be_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"The Resource was not found."}}"#,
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
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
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
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "server byocvpn-0123456789ab was deleted but these resources were left behind: byocvpn-0123456789ab-pip6"
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_deletion_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"OperationNotAllowed","message":"The virtual machine is locked."}}"#,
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
        "DELETE http://cloud/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab?api-version=2024-07-01 rejected with HTTP 409 OperationNotAllowed: The virtual machine is locked."
    );
    Ok(())
}

#[tokio::test]
async fn rejects_an_identifier_without_a_resource_group() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-0123456789ab",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "instance identifier must be <resource group>/<vm name>"
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_nothing_when_the_identifier_has_no_resource_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .terminate_instance(&TerminateInstanceParams {
                region: "westeurope",
                instance_id: "byocvpn-0123456789ab",
            })
            .await,
    );

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}
