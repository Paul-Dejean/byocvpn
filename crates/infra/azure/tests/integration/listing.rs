use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn lists_the_server_with_its_public_addresses() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "byocvpn-westeurope/byocvpn-0123456789ab".to_string(),
            name: Some("byocvpn-0123456789ab".to_string()),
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
async fn lists_the_server_as_spot_when_it_has_the_spot_priority() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z","priority":"Spot"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "byocvpn-westeurope/byocvpn-0123456789ab".to_string(),
            name: Some("byocvpn-0123456789ab".to_string()),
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
        }]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_the_app_did_not_create() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/ci/providers/Microsoft.Compute/virtualMachines/build-agent","name":"build-agent","location":"westeurope","tags":{"team":"ci"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn asks_for_no_address_when_no_server_was_created_by_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/ci/providers/Microsoft.Compute/virtualMachines/build-agent","name":"build-agent","location":"westeurope","tags":{"team":"ci"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider.list_instances(None).await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_it_is_still_being_created()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Creating","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Spawning]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminating_when_it_is_being_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Deleting","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminating]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminated_when_it_was_deleted() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Deleted","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminated]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_running_when_it_is_being_updated() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Updating","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Running]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_in_an_unknown_state_when_the_cloud_reports_a_state_it_does_not_know()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Migrating","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Unknown]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_in_error_when_its_provisioning_failed() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Failed","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Error]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_without_addresses_when_it_has_no_public_address_yet()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{}}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "byocvpn-westeurope/byocvpn-0123456789ab".to_string(),
            name: Some("byocvpn-0123456789ab".to_string()),
            region: "westeurope".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: String::new(),
            public_ip_v6: String::new(),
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
async fn lists_the_servers_of_every_region_when_no_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}},{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-japaneast/providers/Microsoft.Compute/virtualMachines/byocvpn-ba9876543210","name":"byocvpn-ba9876543210","location":"japaneast","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-japaneast/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        [
            "byocvpn-westeurope/byocvpn-0123456789ab",
            "byocvpn-japaneast/byocvpn-ba9876543210",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn lists_only_the_servers_of_the_region_when_a_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}},{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-japaneast/providers/Microsoft.Compute/virtualMachines/byocvpn-ba9876543210","name":"byocvpn-ba9876543210","location":"japaneast","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[{"name":"byocvpn-0123456789ab-pip4","properties":{"ipAddress":"203.0.113.10"}},{"name":"byocvpn-0123456789ab-pip6","properties":{"ipAddress":"2001:db8::10"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-japaneast/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        200,
        r#"{"value":[]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(Some("japaneast")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["byocvpn-japaneast/byocvpn-ba9876543210"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_without_addresses_when_the_addresses_of_its_resource_group_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        200,
        r#"{"value":[{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-0123456789ab","name":"byocvpn-0123456789ab","location":"westeurope","tags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"properties":{"provisioningState":"Succeeded","hardwareProfile":{"vmSize":"Standard_B2ats_v2"},"timeCreated":"2026-01-01T00:00:00Z"}}]}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| (
                instance.id.as_str(),
                instance.public_ip_v4.as_str(),
                instance.public_ip_v6.as_str()
            ))
            .collect::<Vec<(&str, &str, &str)>>(),
        [("byocvpn-westeurope/byocvpn-0123456789ab", "", "")]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_servers_cannot_be_listed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute/virtualMachines?api-version=2024-07-01",
        500,
        r#"{"error":{"code":"InternalServerError","message":"Try again later."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let kind = provider
        .list_instances(None)
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Transient));
    Ok(())
}
