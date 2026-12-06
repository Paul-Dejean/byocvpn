use std::{error::Error as StdError, result::Result as StdResult};

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use byocvpn_core::cloud_provider::{
    CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_provider, build_spawn_params, script_availability_domain, script_boot_image,
    script_existing_network, script_server_addresses,
};

#[tokio::test]
async fn returns_the_running_server_with_its_public_addresses() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        InstanceInfo {
            launched_at: None,
            ..instance
        },
        InstanceInfo {
            id: "ocid1.instance.oc1..server".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-paris-1".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2603:c020:4000:a100::10".to_string(),
            provider: CloudProviderName::Oracle,
            instance_type: "VM.Standard.A1.Flex".to_string(),
            launched_at: None,
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }
    );
    Ok(())
}

#[tokio::test]
async fn sends_one_launch_request_to_the_region() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-paris-1/20160918/instances"]
    );
    Ok(())
}

#[tokio::test]
async fn launches_a_server_with_one_cpu_and_six_gigabytes_of_memory()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("shapeConfig"),
        Some(&json!({"ocpus": 1.0, "memoryInGBs": 6.0}))
    );
    Ok(())
}

#[tokio::test]
async fn launches_the_flexible_arm_shape() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(launch.get("shape"), Some(&json!("VM.Standard.A1.Flex")));
    Ok(())
}

#[tokio::test]
async fn boots_the_ubuntu_image_found_in_the_region() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("sourceDetails"),
        Some(&json!({"sourceType": "image", "imageId": "ocid1.image.oc1..ubuntu"}))
    );
    Ok(())
}

#[tokio::test]
async fn launches_in_the_first_availability_domain_of_the_region()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("availabilityDomain"),
        Some(&json!("abCD:EU-PARIS-1-AD-1"))
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_public_ipv4_and_ipv6_addresses_on_the_subnet_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("createVnicDetails"),
        Some(
            &json!({"subnetId": "ocid1.subnet.oc1..subnet", "assignPublicIp": true, "assignIpv6Ip": true})
        )
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_server_with_the_app_and_the_spawn_id() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("freeformTags"),
        Some(&json!({"created-by": "byocvpn", "byocvpn-spawn-id": "spawn-1"}))
    );
    Ok(())
}

#[tokio::test]
async fn launches_in_the_tenancy_of_the_credentials() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        launch.get("compartmentId"),
        Some(&json!("ocid1.tenancy.oc1..example"))
    );
    Ok(())
}

#[tokio::test]
async fn names_the_server_after_the_app() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(launch.get("displayName"), Some(&json!("byocvpn-server")));
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_private_key_of_the_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    let encoded_script = launch
        .pointer("/metadata/user_data")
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
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    let encoded_script = launch
        .pointer("/metadata/user_data")
        .and_then(Value::as_str)
        .ok_or("no startup script")?;
    let script = String::from_utf8(BASE64.decode(encoded_script)?)?;
    assert!(script.contains("client-public-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_server_is_terminated_while_it_starts() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "instance ocid1.instance.oc1..server entered terminal state TERMINATED"
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_launch_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        500,
        r#"{"code":"InternalError","message":"Out of host capacity."}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "POST http://cloud/iaas.eu-paris-1/20160918/instances rejected with HTTP 500: Out of host capacity."
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_ubuntu_image() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/images?compartmentId=ocid1.tenancy.oc1..example&operatingSystem=Canonical+Ubuntu&operatingSystemVersion=22.04&shape=VM.Standard.A1.Flex&lifecycleState=AVAILABLE",
        200,
        "[]",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "base image Ubuntu 22.04 ARM not found");
    Ok(())
}

#[tokio::test]
async fn launches_nothing_when_the_region_has_no_ubuntu_image() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/images?compartmentId=ocid1.tenancy.oc1..example&operatingSystem=Canonical+Ubuntu&operatingSystemVersion=22.04&shape=VM.Standard.A1.Flex&lifecycleState=AVAILABLE",
        200,
        "[]",
    );
    let provider = build_provider(&server);

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_availability_domain() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    server.respond(
        "GET /identity.eu-paris-1/20160918/availabilityDomains?compartmentId=ocid1.tenancy.oc1..example",
        200,
        "[]",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "no availability domains found in eu-paris-1");
    Ok(())
}

#[tokio::test]
async fn returns_the_server_without_addresses_when_its_network_interface_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    let provider = build_provider(&server);

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        (instance.public_ip_v4, instance.public_ip_v6),
        (String::new(), String::new())
    );
    Ok(())
}
