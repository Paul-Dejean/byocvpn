use std::{collections::BTreeSet, error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
        TerminateInstanceParams,
    },
    managed_resources::ResourceNamespace,
};
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{build_provider, build_spawn_params};

#[tokio::test]
async fn names_and_tags_the_resource_group_after_the_namespace() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Resource group not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope?api-version=2021-04-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_resource_group", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PUT"),
        [ReceivedRequest {
            method: "PUT".to_string(),
            path:
                "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope?api-version=2021-04-01"
                    .to_string(),
            body: r#"{"location":"westeurope","tags":{"created-by":"byocvpn-e2e"}}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_security_group_the_network_and_the_subnet_after_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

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
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_security_group_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.first().ok_or("no security group request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn-e2e"}))
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_network_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(1).ok_or("no network request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn-e2e"}))
    );
    Ok(())
}

#[tokio::test]
async fn places_the_subnet_behind_the_security_group_of_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        201,
        "{}",
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(2).ok_or("no subnet request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/networkSecurityGroup/id"),
        Some(&json!(
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg"
        ))
    );
    Ok(())
}

#[tokio::test]
async fn names_the_server_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    script_created_virtual_machine_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        instance
            .id
            .strip_prefix("byocvpn-e2e-westeurope/byocvpn-e2e-")
            .map(str::len),
        Some(12)
    );
    Ok(())
}

#[tokio::test]
async fn names_the_addresses_the_network_interface_and_the_virtual_machine_after_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    script_created_virtual_machine_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let name = instance.name.ok_or("the server has no name")?;
    assert_eq!(
        server
            .requests_received_with_method("PUT")
            .iter()
            .map(|request| request.path.replace(&name, "byocvpn-e2e-server"))
            .collect::<Vec<String>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-server-pip4?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-server-pip6?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-e2e-server-nic?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-server?api-version=2024-07-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_address_of_the_server_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    script_created_virtual_machine_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.first().ok_or("no address request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn-e2e"}))
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_network_interface_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    script_created_virtual_machine_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(2).ok_or("no network interface request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn-e2e"}))
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_virtual_machine_with_the_namespace_and_the_spawn_id()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    script_created_virtual_machine_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.get("tags"),
        Some(&json!({"created-by": "byocvpn-e2e", "byocvpn-spawn-id": "spawn-1"}))
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_of_the_namespace_with_the_addresses_of_its_resource_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-0123456789ab","name":"byocvpn-e2e-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-e2e-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-e2e-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "byocvpn-e2e-westeurope/byocvpn-e2e-0123456789ab".to_string(),
            name: Some("byocvpn-e2e-0123456789ab".to_string()),
            region: "westeurope".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2001:db8::10".to_string(),
            provider: CloudProviderName::Azure,
            instance_type: "Standard_B2ats_v2".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_of_the_default_namespace_when_the_provider_is_in_another_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_of_another_namespace_when_the_provider_is_in_the_default_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-0123456789ab","name":"byocvpn-e2e-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn deletes_the_server_of_the_namespace_with_its_network_interface_and_addresses()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-0123456789ab?api-version=2024-07-01",
        200,
        "",
    );
    script_network_clean_up_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .terminate_instance(&TerminateInstanceParams {
            region: "westeurope",
            instance_id: "byocvpn-e2e-westeurope/byocvpn-e2e-0123456789ab",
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
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-0123456789ab?api-version=2024-07-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-e2e-0123456789ab-nic?api-version=2024-05-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-0123456789ab-pip4?api-version=2024-05-01".to_string(),
            "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-0123456789ab-pip6?api-version=2024-05-01".to_string(),
        ])
    );
    Ok(())
}

#[tokio::test]
async fn cleans_up_the_resources_of_the_namespace_when_the_virtual_machine_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region_of_the_e2e_namespace(&server);
    script_new_public_addresses_of_the_e2e_namespace(&server);
    script_new_network_interface_of_the_e2e_namespace(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-*?api-version=2024-07-01",
        400,
        r#"{"error":{"code":"InvalidParameter","message":"The password is too weak."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-*?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    script_network_clean_up_of_the_e2e_namespace(&server);
    let provider = build_provider(&server)?.in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    let creations = server.requests_received_with_method("PUT");
    let name = creations
        .get(3)
        .and_then(|request| request.path.rsplit('/').next())
        .and_then(|segment| segment.split('?').next())
        .ok_or("no virtual machine request")?;
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .map(|request| request.path.replace(name, "byocvpn-e2e-server"))
            .collect::<BTreeSet<String>>(),
        BTreeSet::from([
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-server?api-version=2024-07-01".to_string(),
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-e2e-server-nic?api-version=2024-05-01".to_string(),
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-server-pip4?api-version=2024-05-01".to_string(),
            "/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-server-pip6?api-version=2024-05-01".to_string(),
        ])
    );
    Ok(())
}

fn script_ready_region_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    script_registered_resource_providers_of_the_e2e_namespace(server);
    script_existing_resource_group_of_the_e2e_namespace(server);
    script_existing_network_security_group_of_the_e2e_namespace(server);
    script_existing_virtual_network_of_the_e2e_namespace(server);
    script_existing_subnet_of_the_e2e_namespace(server);
}

fn script_new_public_addresses_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip4?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip4?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"203.0.113.10"}}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip6?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip6?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip6?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"2001:db8::10"}}"#,
    );
}

fn script_new_network_interface_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-e2e-*-nic?api-version=2024-05-01",
        201,
        "{}",
    );
}

fn script_created_virtual_machine_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-*?api-version=2024-07-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-e2e-*?api-version=2024-07-01",
        200,
        r#"{"properties":{"timeCreated":"2026-01-01T00:00:00Z"}}"#,
    );
}

fn script_network_clean_up_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-e2e-*-nic?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip4?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-e2e-*-pip6?api-version=2024-05-01",
        200,
        "",
    );
}

fn script_registered_resource_providers_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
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
}

fn script_existing_resource_group_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope?api-version=2021-04-01",
        200,
        r#"{"name":"byocvpn-e2e-westeurope","location":"westeurope"}"#,
    );
}

fn script_existing_network_security_group_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg?api-version=2024-05-01",
        200,
        r#"{"location":"westeurope","tags":{"created-by":"byocvpn-e2e"},"properties":{"securityRules":[{"name":"AllowWireGuard","properties":{"priority":1000,"protocol":"Udp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}},{"name":"AllowHealthEndpoint","properties":{"priority":1001,"protocol":"Tcp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}}]}}"#,
    );
}

fn script_existing_virtual_network_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet?api-version=2024-05-01",
        200,
        r#"{"name":"byocvpn-e2e-vnet"}"#,
    );
}

fn script_existing_subnet_of_the_e2e_namespace(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-e2e-vnet/subnets/byocvpn-e2e-subnet?api-version=2024-05-01",
        200,
        r#"{"properties":{"addressPrefixes":["10.0.0.0/24","fd00::/64"],"networkSecurityGroup":{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-e2e-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-e2e-nsg"}}}"#,
    );
}
