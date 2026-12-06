use std::{error::Error as StdError, result::Result as StdResult};

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use byocvpn_core::cloud_provider::{
    CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_provider, build_spawn_params, script_created_virtual_machine,
    script_existing_network_security_group, script_existing_subnet,
    script_existing_virtual_network, script_network_clean_up, script_new_network_interface,
    script_new_public_addresses, script_ready_region, script_registered_resource_providers,
};

#[tokio::test]
async fn returns_the_running_server_with_its_addresses_and_creation_time()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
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
        }
    );
    Ok(())
}

#[tokio::test]
async fn returns_a_spot_server_when_a_spot_server_is_asked_for() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::Spot))
        .await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
            region: "westeurope".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2001:db8::10".to_string(),
            provider: CloudProviderName::Azure,
            instance_type: "Standard_B2ats_v2".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::Spot,
        }
    );
    Ok(())
}

#[tokio::test]
async fn identifies_the_server_by_its_resource_group_and_a_generated_name()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        instance
            .id
            .strip_prefix("byocvpn-westeurope/byocvpn-")
            .map(str::len),
        Some(12)
    );
    Ok(())
}

#[tokio::test]
async fn names_the_server_as_in_its_identifier() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let name = instance.name.ok_or("the server has no name")?;
    assert_eq!(instance.id, format!("byocvpn-westeurope/{name}"));
    Ok(())
}

#[tokio::test]
async fn creates_the_addresses_the_network_interface_and_the_virtual_machine_in_that_order()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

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
            .map(|request| request.path.replace(&name, "byocvpn-server"))
            .collect::<Vec<String>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip4?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip6?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-server-nic?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-server?api-version=2024-07-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn reserves_a_static_standard_ipv4_address_for_the_server() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.first().ok_or("no address request")?;
    assert_eq!(
        from_str::<Value>(&request.body)?,
        json!({
            "location": "westeurope",
            "sku": {"name": "Standard"},
            "tags": {"created-by": "byocvpn"},
            "properties": {
                "publicIpAllocationMethod": "Static",
                "publicIPAddressVersion": "IPv4"
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn reserves_a_static_standard_ipv6_address_for_the_server() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(1).ok_or("no address request")?;
    assert_eq!(
        from_str::<Value>(&request.body)?,
        json!({
            "location": "westeurope",
            "sku": {"name": "Standard"},
            "tags": {"created-by": "byocvpn"},
            "properties": {
                "publicIpAllocationMethod": "Static",
                "publicIPAddressVersion": "IPv6"
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn attaches_both_addresses_the_subnet_and_the_security_group_to_the_network_interface()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let name = instance.name.ok_or("the server has no name")?;
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(2).ok_or("no network interface request")?;
    assert_eq!(
        from_str::<Value>(&request.body.replace(&name, "byocvpn-server"))?,
        json!({
            "location": "westeurope",
            "tags": {"created-by": "byocvpn"},
            "properties": {
                "networkSecurityGroup": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"},
                "ipConfigurations": [
                    {
                        "name": "ipconfig1",
                        "properties": {
                            "privateIpAllocationMethod": "Dynamic",
                            "privateIPAddressVersion": "IPv4",
                            "subnet": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet"},
                            "publicIpAddress": {
                                "id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip4"
                            },
                            "primary": true
                        }
                    },
                    {
                        "name": "ipconfig2",
                        "properties": {
                            "privateIpAllocationMethod": "Dynamic",
                            "privateIPAddressVersion": "IPv6",
                            "subnet": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet"},
                            "publicIpAddress": {
                                "id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip6"
                            }
                        }
                    }
                ]
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn lets_the_cloud_delete_the_addresses_with_the_interface_when_the_server_is_spot()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::Spot))
        .await?;

    // Then
    let name = instance.name.ok_or("the server has no name")?;
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(2).ok_or("no network interface request")?;
    assert_eq!(
        from_str::<Value>(&request.body.replace(&name, "byocvpn-server"))?,
        json!({
            "location": "westeurope",
            "tags": {"created-by": "byocvpn"},
            "properties": {
                "networkSecurityGroup": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"},
                "ipConfigurations": [
                    {
                        "name": "ipconfig1",
                        "properties": {
                            "privateIpAllocationMethod": "Dynamic",
                            "privateIPAddressVersion": "IPv4",
                            "subnet": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet"},
                            "publicIpAddress": {
                                "id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip4",
                                "properties": {"deleteOption": "Delete"}
                            },
                            "primary": true
                        }
                    },
                    {
                        "name": "ipconfig2",
                        "properties": {
                            "privateIpAllocationMethod": "Dynamic",
                            "privateIPAddressVersion": "IPv6",
                            "subnet": {"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet"},
                            "publicIpAddress": {
                                "id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-server-pip6",
                                "properties": {"deleteOption": "Delete"}
                            }
                        }
                    }
                ]
            }
        })
    );
    Ok(())
}

#[tokio::test]
async fn attaches_the_network_interface_it_created_to_the_virtual_machine()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let name = instance.name.ok_or("the server has no name")?;
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    assert_eq!(
        from_str::<Value>(&request.body.replace(&name, "byocvpn-server"))?
            .pointer("/properties/networkProfile/networkInterfaces"),
        Some(
            &json!([{"id": "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-server-nic"}])
        )
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_virtual_machine_with_the_app_and_the_spawn_id() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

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
        Some(&json!({"created-by": "byocvpn", "byocvpn-spawn-id": "spawn-1"}))
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_a_spot_virtual_machine_capped_at_the_regular_price_when_the_server_is_spot()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::Spot))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        (
            body.pointer("/properties/priority"),
            body.pointer("/properties/evictionPolicy"),
            body.pointer("/properties/billingProfile")
        ),
        (
            Some(&json!("Spot")),
            Some(&json!("Delete")),
            Some(&json!({"maxPrice": -1.0}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_private_key_of_the_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    let encoded_script = body
        .pointer("/properties/osProfile/customData")
        .and_then(Value::as_str)
        .ok_or("no startup script")?;
    let script = String::from_utf8(BASE64.decode(encoded_script)?)?;
    assert!(script.contains("server-private-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_public_key_of_the_client()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    let encoded_script = body
        .pointer("/properties/osProfile/customData")
        .and_then(Value::as_str)
        .ok_or("no startup script")?;
    let script = String::from_utf8(BASE64.decode(encoded_script)?)?;
    assert!(script.contains("client-public-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn creates_the_cheapest_size_the_region_offers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        200,
        r#"{"value":[{"resourceType":"virtualMachines","name":"Standard_D2s_v5","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]},{"resourceType":"virtualMachines","name":"Standard_B2s_v2","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+priceType+eq+%27Consumption%27+and+%28armSkuName+eq+%27Standard_D2s_v5%27+or+armSkuName+eq+%27Standard_B2s_v2%27%29",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Series","skuName":"Standard_D2s_v5","unitOfMeasure":"1 Hour","armSkuName":"Standard_D2s_v5"},{"retailPrice":0.25,"productName":"Virtual Machines Series","skuName":"Standard_B2s_v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2s_v2"}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/hardwareProfile/vmSize"),
        Some(&json!("Standard_B2s_v2"))
    );
    Ok(())
}

#[tokio::test]
async fn boots_the_arm_image_when_the_cheapest_size_is_arm() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        200,
        r#"{"value":[{"resourceType":"virtualMachines","name":"Standard_D2s_v5","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]},{"resourceType":"virtualMachines","name":"Standard_B2pts_v2","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"Arm64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+priceType+eq+%27Consumption%27+and+%28armSkuName+eq+%27Standard_D2s_v5%27+or+armSkuName+eq+%27Standard_B2pts_v2%27%29",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Series","skuName":"Standard_D2s_v5","unitOfMeasure":"1 Hour","armSkuName":"Standard_D2s_v5"},{"retailPrice":0.25,"productName":"Virtual Machines Series","skuName":"Standard_B2pts_v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2pts_v2"}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/storageProfile/imageReference/sku"),
        Some(&json!("22_04-lts-arm64"))
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_size_the_subscription_cannot_use_in_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        200,
        r#"{"value":[{"resourceType":"virtualMachines","name":"Standard_B2s_v2","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[{"type":"Location"}]},{"resourceType":"virtualMachines","name":"Standard_D2s_v5","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+priceType+eq+%27Consumption%27+and+%28armSkuName+eq+%27Standard_D2s_v5%27%29",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Series","skuName":"Standard_D2s_v5","unitOfMeasure":"1 Hour","armSkuName":"Standard_D2s_v5"}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/hardwareProfile/vmSize"),
        Some(&json!("Standard_D2s_v5"))
    );
    Ok(())
}

#[tokio::test]
async fn reads_every_page_of_the_sizes_of_the_region() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        200,
        &format!(
            r#"{{"value":[{{"resourceType":"virtualMachines","name":"Standard_D2s_v5","capabilities":[{{"name":"vCPUs","value":"2"}},{{"name":"MemoryGB","value":"4"}},{{"name":"HyperVGenerations","value":"V1,V2"}},{{"name":"CpuArchitectureType","value":"x64"}},{{"name":"LowPriorityCapable","value":"True"}}],"restrictions":[]}}],"nextLink":"{}/skus-page-2"}}"#,
            server.get_url()
        ),
    );
    server.respond(
        "GET /skus-page-2",
        200,
        r#"{"value":[{"resourceType":"virtualMachines","name":"Standard_B2s_v2","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"4"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]}]}"#,
    );
    server.respond(
        "GET /api/retail/prices?api-version=2023-01-01-preview&%24filter=serviceName+eq+%27Virtual+Machines%27+and+armRegionName+eq+%27westeurope%27+and+priceType+eq+%27Consumption%27+and+%28armSkuName+eq+%27Standard_D2s_v5%27+or+armSkuName+eq+%27Standard_B2s_v2%27%29",
        200,
        r#"{"Items":[{"retailPrice":0.5,"productName":"Virtual Machines Series","skuName":"Standard_D2s_v5","unitOfMeasure":"1 Hour","armSkuName":"Standard_D2s_v5"},{"retailPrice":0.25,"productName":"Virtual Machines Series","skuName":"Standard_B2s_v2","unitOfMeasure":"1 Hour","armSkuName":"Standard_B2s_v2"}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/hardwareProfile/vmSize"),
        Some(&json!("Standard_B2s_v2"))
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_cheapest_reference_size_when_the_sizes_of_the_region_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        500,
        "unavailable",
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/hardwareProfile/vmSize"),
        Some(&json!("Standard_B2ats_v2"))
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_cheapest_reference_size_when_the_region_reports_no_usable_size()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter=location%20eq%20%27westeurope%27",
        200,
        r#"{"value":[{"resourceType":"virtualMachines","name":"Standard_E2s_v5","capabilities":[{"name":"vCPUs","value":"2"},{"name":"MemoryGB","value":"16"},{"name":"HyperVGenerations","value":"V1,V2"},{"name":"CpuArchitectureType","value":"x64"},{"name":"LowPriorityCapable","value":"True"}],"restrictions":[]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let request = requests.get(3).ok_or("no virtual machine request")?;
    let body: Value = from_str(&request.body)?;
    assert_eq!(
        body.pointer("/properties/hardwareProfile/vmSize"),
        Some(&json!("Standard_B2ats_v2"))
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_next_size_when_the_cloud_refuses_the_first() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        200,
        r#"{"properties":{"timeCreated":"2026-01-01T00:00:00Z"}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
            region: "westeurope".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2001:db8::10".to_string(),
            provider: CloudProviderName::Azure,
            instance_type: "Standard_B2ts_v2".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_cloud_refuses_every_size() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    let failure = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err();

    // Then
    let message = failure.map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "no VM size could be created in westeurope");
    Ok(())
}

#[tokio::test]
async fn tries_every_reference_size_before_it_gives_up() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("hardwareProfile")
            .iter()
            .map(
                |request| from_str::<Value>(&request.body).ok().and_then(|body| body
                    .pointer("/properties/hardwareProfile/vmSize")
                    .and_then(Value::as_str)
                    .map(ToString::to_string))
            )
            .collect::<Vec<Option<String>>>(),
        [
            Some("Standard_B2ats_v2".to_string()),
            Some("Standard_B2ts_v2".to_string()),
            Some("Standard_B1s".to_string()),
            Some("Standard_F1als_v7".to_string()),
            Some("Standard_D2als_v6".to_string()),
            Some("Standard_D2ls_v5".to_string()),
            Some("Standard_D2s_v3".to_string()),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn skips_the_size_without_spot_support_when_every_size_is_refused_for_a_spot_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::Spot))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Standard_B1s")
            .len(),
        0
    );
    Ok(())
}

#[tokio::test]
async fn deletes_the_virtual_machine_the_network_interface_and_the_addresses_when_no_size_could_be_created()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .filter_map(|request| request.path.split('/').rev().nth(1))
            .collect::<Vec<&str>>(),
        [
            "virtualMachines",
            "networkInterfaces",
            "publicIPAddresses",
            "publicIPAddresses",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn stops_at_the_first_size_when_the_refusal_is_not_about_the_size()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        400,
        r#"{"error":{"code":"InvalidParameter","message":"The password is too weak."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("hardwareProfile")
            .len(),
        1
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_code_of_the_cloud_when_the_virtual_machine_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        400,
        r#"{"error":{"code":"InvalidParameter","message":"The password is too weak."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    let failure = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err();

    // Then
    assert_eq!(
        failure.and_then(|error| error.to_payload().code),
        Some("InvalidParameter".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn deletes_the_virtual_machine_the_network_interface_and_the_addresses_when_the_virtual_machine_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        400,
        r#"{"error":{"code":"InvalidParameter","message":"The password is too weak."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .filter_map(|request| request.path.split('/').rev().nth(1))
            .collect::<Vec<&str>>(),
        [
            "virtualMachines",
            "networkInterfaces",
            "publicIPAddresses",
            "publicIPAddresses",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_spawn_failure_when_the_clean_up_fails_too() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"SkuNotAvailable","message":"The requested size is not available."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let failure = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err();

    // Then
    let message = failure.map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "no VM size could be created in westeurope");
    Ok(())
}

#[tokio::test]
async fn creates_no_virtual_machine_when_an_address_cannot_be_reserved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        409,
        r#"{"error":{"code":"PublicIPCountLimitReached","message":"Cannot create more public IP addresses."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("hardwareProfile")
            .len(),
        0
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_code_of_the_cloud_when_an_address_cannot_be_reserved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        409,
        r#"{"error":{"code":"PublicIPCountLimitReached","message":"Cannot create more public IP addresses."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    let failure = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err();

    // Then
    assert_eq!(
        failure.and_then(|error| error.to_payload().code),
        Some("PublicIPCountLimitReached".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_server_without_addresses_when_they_cannot_be_read_back()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        201,
        "{}",
    );
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    let instance = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        (instance.public_ip_v4, instance.public_ip_v6),
        (String::new(), String::new())
    );
    Ok(())
}

#[tokio::test]
async fn reuses_an_address_that_already_exists_for_the_server() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"203.0.113.10"}}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"2001:db8::10"}}"#,
    );
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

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
            .map(|request| request.path.replace(&name, "byocvpn-server"))
            .collect::<Vec<String>>(),
        [
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-server-nic?api-version=2024-05-01",
            "/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-server?api-version=2024-07-01",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn prepares_the_region_before_it_creates_the_server() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_registered_resource_providers(&server);
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        404,
        r#"{"error":{"code":"ResourceGroupNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        201,
        "{}",
    );
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    script_created_virtual_machine(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("PUT")
            .first()
            .map(|request| request.path.as_str()),
        Some("/subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01")
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_reason_of_the_cloud_when_creating_the_virtual_machine_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/vm-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/vm-1",
        200,
        r#"{"status":"Failed","error":{"message":"Allocation failed."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        200,
        "",
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "ARM operation rejected: Allocation failed. (http://cloud/operations/vm-1)"
    );
    Ok(())
}

#[tokio::test]
async fn deletes_the_virtual_machine_before_its_network_interface_and_addresses_when_its_creation_failed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/vm-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/vm-1",
        200,
        r#"{"status":"Failed","error":{"message":"Allocation failed."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        200,
        "",
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .filter_map(|request| request.path.split('/').rev().nth(1))
            .collect::<Vec<&str>>(),
        [
            "virtualMachines",
            "networkInterfaces",
            "publicIPAddresses",
            "publicIPAddresses",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn deletes_the_network_interface_and_addresses_when_the_failed_virtual_machine_is_already_gone()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/vm-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/vm-1",
        200,
        r#"{"status":"Failed","error":{"message":"Allocation failed."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .filter_map(|request| request.path.split('/').rev().nth(1))
            .collect::<Vec<&str>>(),
        [
            "virtualMachines",
            "networkInterfaces",
            "publicIPAddresses",
            "publicIPAddresses",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_spawn_failure_when_the_failed_virtual_machine_cannot_be_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/vm-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/vm-1",
        200,
        r#"{"status":"Failed","error":{"message":"Allocation failed."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"OperationNotAllowed","message":"The virtual machine is locked."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "ARM operation rejected: Allocation failed. (http://cloud/operations/vm-1)"
    );
    Ok(())
}

#[tokio::test]
async fn still_deletes_the_network_interface_and_addresses_when_the_failed_virtual_machine_cannot_be_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_ready_region(&server);
    script_new_public_addresses(&server);
    script_new_network_interface(&server);
    server.respond_with_header(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        (
            "Azure-AsyncOperation",
            &format!("{}/operations/vm-1", server.get_url()),
        ),
        "{}",
    );
    server.respond(
        "GET /operations/vm-1",
        200,
        r#"{"status":"Failed","error":{"message":"Allocation failed."}}"#,
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        409,
        r#"{"error":{"code":"OperationNotAllowed","message":"The virtual machine is locked."}}"#,
    );
    script_network_clean_up(&server);
    let provider = build_provider(&server)?;

    // When
    drop(
        provider
            .spawn_instance(&build_spawn_params(CapacityMode::OnDemand))
            .await,
    );

    // Then
    assert_eq!(
        server
            .requests_received_with_method("DELETE")
            .iter()
            .filter_map(|request| request.path.split('/').rev().nth(1))
            .collect::<Vec<&str>>(),
        [
            "virtualMachines",
            "networkInterfaces",
            "publicIPAddresses",
            "publicIPAddresses",
        ]
    );
    Ok(())
}
