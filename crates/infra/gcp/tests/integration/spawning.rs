use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
        SpawnInstanceParams,
    },
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_spawn_params, connect_provider, respond_to_compute, script_boot_image,
    script_enabled_api, script_existing_subnet,
};

#[tokio::test]
async fn launches_the_server_in_the_first_zone_of_the_region() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/compute/v1/projects/example-project/zones/europe-west9-a/instances?%24alt=json&%24apiVersion=2026-09-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn launches_the_smallest_shared_core_machine() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/machineType"),
        Some(&json!(
            "https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro"
        ))
    );
    Ok(())
}

#[tokio::test]
async fn boots_a_ten_gigabyte_standard_disk_from_the_ubuntu_image_and_deletes_it_with_the_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/disks"),
        Some(&json!([{
            "autoDelete": true,
            "boot": true,
            "initializeParams": {
                "diskSizeGb": "10",
                "diskType": "https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/diskTypes/pd-standard",
                "sourceImage": "https://www.googleapis.com/compute/v1/projects/ubuntu-os-cloud/global/images/ubuntu-2204-jammy-v20260101"
            }
        }]))
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_public_ipv4_and_ipv6_addresses_on_the_subnet_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/networkInterfaces"),
        Some(&json!([{
            "accessConfigs": [{
                "name": "External NAT",
                "networkTier": "PREMIUM",
                "type": "ONE_TO_ONE_NAT"
            }],
            "ipv6AccessConfigs": [{
                "name": "External IPv6",
                "networkTier": "PREMIUM",
                "type": "DIRECT_IPV6"
            }],
            "stackType": "IPV4_IPV6",
            "subnetwork": "https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet"
        }]))
    );
    Ok(())
}

#[tokio::test]
async fn labels_the_server_with_the_app_and_the_spawn_id() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/labels"),
        Some(&json!({"created-by": "byocvpn", "byocvpn-spawn-id": "spawn-1"}))
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_server_so_the_firewall_rules_apply_to_it() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(body.pointer("/tags"), Some(&json!({"items": ["byocvpn"]})));
    Ok(())
}

#[tokio::test]
async fn keeps_the_default_scheduling_when_the_server_is_on_demand()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(body.get("scheduling"), None);
    Ok(())
}

#[tokio::test]
async fn asks_for_a_spot_server_deleted_on_reclaim_when_the_server_is_spot()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(
        provider
            .spawn_instance(&SpawnInstanceParams {
                capacity_mode: CapacityMode::Spot,
                ..build_spawn_params()
            })
            .await,
    );

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/scheduling"),
        Some(&json!({
            "automaticRestart": false,
            "instanceTerminationAction": "DELETE",
            "onHostMaintenance": "TERMINATE",
            "provisioningModel": "SPOT"
        }))
    );
    Ok(())
}

#[tokio::test]
async fn names_the_server_after_the_app() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    let name = body.get("name").and_then(Value::as_str).ok_or("no name")?;
    assert!(name.starts_with("byocvpn-"), "{name}");
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_private_key_of_the_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    let script = body
        .pointer("/metadata/items/0/value")
        .and_then(Value::as_str)
        .ok_or("no startup script")?;
    assert!(script.contains("server-private-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_public_key_of_the_client()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    let script = body
        .pointer("/metadata/items/0/value")
        .and_then(Value::as_str)
        .ok_or("no startup script")?;
    assert!(script.contains("client-public-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn passes_the_startup_script_under_the_key_the_cloud_runs_at_boot()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/metadata/items/0/key"),
        Some(&json!("startup-script"))
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_ubuntu_image_family_does_not_exist() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    respond_to_compute(
        &server,
        "GET",
        "projects/ubuntu-os-cloud/global/images/family/ubuntu-2204-lts",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "base image Ubuntu 22.04 LTS not found");
    Ok(())
}

#[tokio::test]
async fn launches_nothing_when_the_ubuntu_image_family_does_not_exist()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    respond_to_compute(
        &server,
        "GET",
        "projects/ubuntu-os-cloud/global/images/family/ubuntu-2204-lts",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_image_has_no_link() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    respond_to_compute(
        &server,
        "GET",
        "projects/ubuntu-os-cloud/global/images/family/ubuntu-2204-lts",
        200,
        r#"{"name":"ubuntu-2204-jammy-v20260101"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "image is missing selfLink");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_launch_operation_ends_with_an_error() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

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
        "compute.instances.create did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED)"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_error_code_of_the_operation_when_the_launch_fails()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_of_the_operation_when_it_gives_no_known_code()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":503,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"ZONE_RESOURCE_POOL_EXHAUSTED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let kind = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Transient));
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_cloud_rejects_the_launch()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.instances.create failed");
    Ok(())
}

#[tokio::test]
async fn creates_the_subnet_of_the_region_when_it_is_missing() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/subnetworks",
        200,
        r#"{"items":{}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/regions/europe-west9/subnetworks",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/compute/v1/projects/example-project/regions/europe-west9/subnetworks?%24alt=json&%24apiVersion=2026-09-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_running_server_with_its_public_addresses() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            launched_at: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
            region: "europe-west9".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2600:1900:4000:a100::10".to_string(),
            provider: CloudProviderName::Gcp,
            instance_type: "e2-micro".to_string(),
            launched_at: None,
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }
    );
    Ok(())
}

#[tokio::test]
async fn returns_a_spot_server_when_the_server_is_spot() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider
        .spawn_instance(&SpawnInstanceParams {
            capacity_mode: CapacityMode::Spot,
            ..build_spawn_params()
        })
        .await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            launched_at: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
            region: "europe-west9".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2600:1900:4000:a100::10".to_string(),
            provider: CloudProviderName::Gcp,
            instance_type: "e2-micro".to_string(),
            launched_at: None,
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::Spot,
        }
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_server_without_addresses_when_it_has_no_network_interface()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        InstanceInfo {
            id: String::new(),
            name: None,
            launched_at: None,
            ..instance
        },
        InstanceInfo {
            id: String::new(),
            name: None,
            region: "europe-west9".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: String::new(),
            public_ip_v6: String::new(),
            provider: CloudProviderName::Gcp,
            instance_type: "e2-micro".to_string(),
            launched_at: None,
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }
    );
    Ok(())
}

#[tokio::test]
async fn identifies_the_returned_server_by_its_zone_and_name() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        instance.id.strip_prefix("europe-west9-a/"),
        instance.name.as_deref()
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_name_it_launched_the_server_with() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.get("name").and_then(Value::as_str),
        instance.name.as_deref()
    );
    Ok(())
}

#[tokio::test]
async fn reads_the_addresses_of_the_server_it_just_launched() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let reads = server.requests_received_with_method("GET");
    let last_read = reads.last().ok_or("no read request")?;
    assert_eq!(
        last_read
            .path
            .strip_prefix("/compute/v1/projects/example-project/zones/europe-west9-a/instances/")
            .and_then(|rest| rest.strip_suffix("?%24alt=json&%24apiVersion=2026-09-01")),
        instance.name.as_deref()
    );
    Ok(())
}

#[tokio::test]
async fn records_when_the_server_was_launched() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        200,
        r#"{"name":"byocvpn-0123456789ab","status":"RUNNING","networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert!(instance.launched_at.is_some());
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_launched_server_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_subnet(&server, "europe-west9");
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/zones/europe-west9-a/instances/byocvpn-*",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.instances.get failed");
    Ok(())
}

#[tokio::test]
async fn sends_a_bearer_token_with_the_requests_made_through_the_google_client()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.list_instances(None).await?;

    // Then
    assert_eq!(
        server
            .header_values_received("authorization")
            .iter()
            .map(|value| value.split_once(' ').map(|(scheme, _token)| scheme))
            .collect::<Vec<Option<&str>>>(),
        [Some("Bearer")]
    );
    Ok(())
}

#[tokio::test]
async fn sends_a_bearer_token_with_the_requests_it_makes_itself() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    script_enabled_api(&server, "cloudbilling.googleapis.com");
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_api").await?;

    // Then
    assert_eq!(
        server
            .header_values_received("authorization")
            .iter()
            .map(|value| value.split_once(' ').map(|(scheme, _token)| scheme))
            .collect::<Vec<Option<&str>>>(),
        [Some("Bearer"), Some("Bearer")]
    );
    Ok(())
}
