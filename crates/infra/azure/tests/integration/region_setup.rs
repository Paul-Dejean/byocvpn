use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_provider, script_existing_network_security_group, script_existing_resource_group,
    script_existing_subnet, script_existing_virtual_network, script_registered_resource_providers,
};

#[tokio::test]
async fn creates_the_resource_group_of_the_region_when_it_does_not_exist()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Resource group not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PUT"),
        [ReceivedRequest {
            method: "PUT".to_string(),
            path: "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01"
                .to_string(),
            body: r#"{"location":"westeurope","tags":{"created-by":"byocvpn"}}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_resource_group_when_the_region_already_has_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_resource_group(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("PUT"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_resource_group_cannot_be_read() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        403,
        r#"{"error":{"code":"AuthorizationFailed","message":"Not allowed to read resource groups."}}"#,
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
        "GET http://cloud/subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01 rejected with HTTP 403 AuthorizationFailed: Not allowed to read resource groups."
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_resource_group_cannot_be_created() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Resource group not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        409,
        r#"{"error":{"code":"ResourceGroupBeingDeleted","message":"The resource group is being deleted."}}"#,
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
        "PUT http://cloud/subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01 rejected with HTTP 409 ResourceGroupBeingDeleted: The resource group is being deleted."
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_security_group_the_network_and_the_subnet_in_that_order_when_the_region_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("PUT")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn allows_wireguard_over_udp_from_anywhere_when_it_creates_the_security_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        body.pointer("/properties/securityRules/0"),
        Some(&json!({
            "name": "AllowWireGuard",
            "properties": {
                "priority": 1000,
                "protocol": "UDP",
                "access": "Allow",
                "direction": "Inbound",
                "sourceAddressPrefix": "*",
                "sourcePortRange": "*",
                "destinationAddressPrefix": "*",
                "destinationPortRange": "51820"
            }
        }))
    );
    Ok(())
}

#[tokio::test]
async fn allows_the_health_endpoint_over_tcp_from_anywhere_when_it_creates_the_security_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        body.pointer("/properties/securityRules/1"),
        Some(&json!({
            "name": "AllowHealthEndpoint",
            "properties": {
                "priority": 1001,
                "protocol": "TCP",
                "access": "Allow",
                "direction": "Inbound",
                "sourceAddressPrefix": "*",
                "sourcePortRange": "*",
                "destinationAddressPrefix": "*",
                "destinationPortRange": "51820"
            }
        }))
    );
    Ok(())
}

#[tokio::test]
async fn opens_no_other_port_when_it_creates_the_security_group() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        body.pointer("/properties/securityRules")
            .and_then(Value::as_array)
            .map(Vec::len),
        Some(2)
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_security_group_in_the_region_with_the_tag_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        (body.get("location"), body.get("tags")),
        (
            Some(&json!("westeurope")),
            Some(&json!({"created-by": "byocvpn"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_dual_stack_network_when_the_region_has_none() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.get(1).ok_or("no network request")?.body)?;
    assert_eq!(
        body,
        json!({
            "location": "westeurope",
            "tags": {"created-by": "byocvpn"},
            "properties": {
                "addressSpace": {"addressPrefixes": ["10.0.0.0/16", "fd00::/48"]}
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_dual_stack_subnet_behind_the_security_group_when_the_region_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.get(2).ok_or("no subnet request")?.body)?;
    assert_eq!(
        body,
        json!({
            "properties": {
                "addressPrefixes": ["10.0.0.0/24", "fd00::/64"],
                "networkSecurityGroup": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"}
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn changes_nothing_when_the_network_of_the_region_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("PUT"), []);
    Ok(())
}

#[tokio::test]
async fn restores_the_rules_when_the_security_group_lost_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        r#"{"location":"westeurope","tags":{"created-by":"byocvpn","owner":"paul"},"properties":{"securityRules":[{"name":"AllowWireGuard","properties":{"priority":1000,"protocol":"Udp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}}]}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        "{}",
    );
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        body.pointer("/properties/securityRules"),
        Some(&json!([
                    {
                        "name": "AllowWireGuard",
                        "properties": {
                            "priority": 1000,
                            "protocol": "UDP",
                            "access": "Allow",
                            "direction": "Inbound",
                            "sourceAddressPrefix": "*",
                            "sourcePortRange": "*",
                            "destinationAddressPrefix": "*",
                            "destinationPortRange": "51820"
                        }
                    },
                    {
                        "name": "AllowHealthEndpoint",
                        "properties": {
                            "priority": 1001,
                            "protocol": "TCP",
                            "access": "Allow",
                            "direction": "Inbound",
                            "sourceAddressPrefix": "*",
                            "sourcePortRange": "*",
                            "destinationAddressPrefix": "*",
                            "destinationPortRange": "51820"
                        }
                    }
        ]))
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_tags_of_the_security_group_when_it_restores_its_rules()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        r#"{"location":"westeurope","tags":{"created-by":"byocvpn","owner":"paul"},"properties":{"securityRules":[]}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        "{}",
    );
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no security group request")?.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn", "owner": "paul"}))
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_rules_when_a_rule_of_the_security_group_was_changed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        r#"{"location":"westeurope","properties":{"securityRules":[{"name":"AllowWireGuard","properties":{"priority":1000,"protocol":"Udp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"22"}},{"name":"AllowHealthEndpoint","properties":{"priority":1001,"protocol":"Tcp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}}]}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        "{}",
    );
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("PUT")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn adds_the_ipv6_range_when_the_subnet_only_has_ipv4() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        r#"{"properties":{"addressPrefixes":["10.0.0.0/24"],"networkSecurityGroup":{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"}}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no subnet request")?.body)?;
    assert_eq!(
        body,
        json!({
            "properties": {
                "addressPrefixes": ["10.0.0.0/24", "fd00::/64"],
                "networkSecurityGroup": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"}
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn attaches_the_security_group_and_keeps_the_ranges_when_the_subnet_has_another_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        r#"{"properties":{"addressPrefixes":["10.0.9.0/24","fd00:9::/64"],"networkSecurityGroup":{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/other"}}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        "{}",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no subnet request")?.body)?;
    assert_eq!(
        body,
        json!({
            "properties": {
                "addressPrefixes": ["10.0.9.0/24", "fd00:9::/64"],
                "networkSecurityGroup": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"}
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_subnet_alone_when_its_security_group_only_differs_by_case()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        r#"{"properties":{"addressPrefixes":["10.0.0.0/24","fd00::/64"],"networkSecurityGroup":{"id":"/SUBSCRIPTIONS/SUB-1/RESOURCEGROUPS/BYOCVPN-WESTEUROPE/PROVIDERS/MICROSOFT.NETWORK/NETWORKSECURITYGROUPS/BYOCVPN-NSG"}}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("PUT"), []);
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_the_spawn_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_enable_region_step("launch", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "azure has no job step with id launch");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_enable_region_step("reticulate_splines", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "azure has no job step with id reticulate_splines");
    Ok(())
}

#[tokio::test]
async fn has_no_account_step_to_run() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_provision_account_step("region_vnet")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "azure has no job step with id region_vnet");
    Ok(())
}

#[tokio::test]
async fn changes_nothing_when_the_spawn_job_verifies_a_region_that_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_registered_resource_providers(&server);
    script_existing_resource_group(&server);
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_spawn_step("setup_network", "westeurope")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("PUT"),
            server.requests_received_with_method("POST")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn registers_a_resource_provider_when_the_subscription_has_not_registered_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute?api-version=2021-04-01",
        200,
        r#"{"registrationState":"NotRegistered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Resources?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
    server.respond(
        "POST /subscriptions/sub-1/providers/Microsoft.Compute/register?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registering"}"#,
    );
    script_existing_resource_group(&server);
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_spawn_step("setup_network", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path:
                "/subscriptions/sub-1/providers/Microsoft.Compute/register?api-version=2021-04-01"
                    .to_string(),
            body: "{}".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn repairs_the_region_when_the_spawn_job_finds_its_resource_group_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_registered_resource_providers(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Resource group not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        "{}",
    );
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_spawn_step("setup_network", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("PUT")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01"]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_a_resource_provider_registration_is_refused() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        200,
        r#"{"registrationState":"NotRegistered"}"#,
    );
    server.respond(
        "POST /subscriptions/sub-1/providers/Microsoft.Network/register?api-version=2021-04-01",
        403,
        r#"{"error":{"code":"AuthorizationFailed","message":"Not allowed to register providers."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_spawn_step("setup_network", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "POST http://cloud/subscriptions/sub-1/providers/Microsoft.Network/register?api-version=2021-04-01 rejected with HTTP 403 AuthorizationFailed: Not allowed to register providers."
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_no_spawn_step_other_than_the_network_check()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    provider.run_spawn_step("launch", "westeurope").await?;
    provider
        .run_spawn_step("wireguard_ready", "westeurope")
        .await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}

#[tokio::test]
async fn rejects_a_region_step_given_to_the_spawn_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_spawn_step("region_vnet", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "azure has no job step with id region_vnet");
    Ok(())
}

#[tokio::test]
async fn creates_no_resource_group_when_the_cloud_answers_with_an_empty_body()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        200,
        "",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("PUT"), []);
    Ok(())
}

#[tokio::test]
async fn fails_at_once_when_the_registration_of_a_resource_provider_cannot_be_followed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        200,
        r#"{"registrationState":"NotRegistered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        403,
        r#"{"error":{"code":"AuthorizationFailed","message":"Not allowed to read providers."}}"#,
    );
    server.respond(
        "POST /subscriptions/sub-1/providers/Microsoft.Network/register?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registering"}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .run_spawn_step("setup_network", "westeurope")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01 rejected with HTTP 403 AuthorizationFailed: Not allowed to read providers."
    );
    Ok(())
}
