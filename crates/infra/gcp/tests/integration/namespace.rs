use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_spawn_params, connect_provider_in_namespace, respond_to_compute, script_boot_image,
};

#[tokio::test]
async fn names_the_network_after_the_namespace_when_it_creates_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-e2e-vpc",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-e2e-vpc",
        200,
        r#"{"name":"byocvpn-e2e-vpc","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-e2e-vpc"}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/global/networks",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider.run_provision_account_step("setup_vpc").await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/compute/v1/projects/example-project/global/networks?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"autoCreateSubnetworks":false,"description":"byocvpn WireGuard VPN network","name":"byocvpn-e2e-vpc"}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn looks_for_the_network_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-e2e-vpc",
        200,
        r#"{"name":"byocvpn-e2e-vpc","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-e2e-vpc"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider.run_provision_account_step("setup_vpc").await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "GET".to_string(),
            path: "/compute/v1/projects/example-project/global/networks/byocvpn-e2e-vpc?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: String::new(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_firewall_rule_after_the_namespace_and_applies_it_to_servers_tagged_with_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv6",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/global/firewalls",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "allowed": [
                {"IPProtocol": "udp", "ports": ["51820"]},
                {"IPProtocol": "tcp", "ports": ["51820"]}
            ],
            "description": "Allow WireGuard UDP and health TCP on 51820 (IPv4) for byocvpn",
            "direction": "INGRESS",
            "name": "byocvpn-e2e-wireguard-ipv4",
            "network": "https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-e2e-vpc",
            "priority": 1000,
            "sourceRanges": ["0.0.0.0/0"],
            "targetTags": ["byocvpn-e2e"]
        })
    );
    Ok(())
}

#[tokio::test]
async fn names_the_ipv6_firewall_rule_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv6",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/global/firewalls",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.get(1).ok_or("no second creation request")?.body)?;
    assert_eq!(
        body.pointer("/name"),
        Some(&json!("byocvpn-e2e-wireguard-ipv6"))
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_firewall_alone_when_both_rules_apply_to_servers_tagged_with_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-e2e-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn-e2e"]}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-e2e-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn-e2e"]}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .map(|request| (request.method.as_str(), request.path.as_str()))
            .collect::<Vec<(&str, &str)>>(),
        [
            (
                "GET",
                "/compute/v1/projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4?%24alt=json&%24apiVersion=2026-09-01"
            ),
            (
                "GET",
                "/compute/v1/projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv6?%24alt=json&%24apiVersion=2026-09-01"
            )
        ]
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_rule_when_it_applies_to_servers_tagged_with_another_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-e2e-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-e2e-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn-e2e"]}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PATCH"),
        [ReceivedRequest {
            method: "PATCH".to_string(),
            path: "/compute/v1/projects/example-project/global/firewalls/byocvpn-e2e-wireguard-ipv4?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"direction":"INGRESS","priority":1000,"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn-e2e"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_subnet_after_the_namespace_and_puts_it_in_the_network_of_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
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
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "description": "byocvpn WireGuard subnet",
            "ipCidrRange": "10.0.0.0/20",
            "ipv6AccessType": "EXTERNAL",
            "name": "byocvpn-e2e-subnet",
            "network": "https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-e2e-vpc",
            "privateIpGoogleAccess": false,
            "region": "https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9",
            "stackType": "IPV4_IPV6"
        })
    );
    Ok(())
}

#[tokio::test]
async fn looks_for_the_subnet_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "GET".to_string(),
            path: "/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: String::new(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn upgrades_the_subnet_named_after_the_namespace_when_it_only_has_ipv4()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_ONLY","fingerprint":"abc=","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider
        .run_enable_region_step("region_subnet", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("PATCH")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet?%24alt=json&%24apiVersion=2026-09-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_server_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
    );
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    let name = body.get("name").and_then(Value::as_str).ok_or("no name")?;
    assert!(name.starts_with("byocvpn-e2e-"), "{name}");
    Ok(())
}

#[tokio::test]
async fn labels_the_server_as_created_by_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
    );
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/labels"),
        Some(&json!({"created-by": "byocvpn-e2e", "byocvpn-spawn-id": "spawn-1"}))
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_server_with_the_namespace_so_its_firewall_rules_apply()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet",
        200,
        r#"{"name":"byocvpn-e2e-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-e2e-subnet"}"#,
    );
    script_boot_image(&server);
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/zones/europe-west9-a/instances",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        body.pointer("/tags"),
        Some(&json!({"items": ["byocvpn-e2e"]}))
    );
    Ok(())
}

#[tokio::test]
async fn asks_only_for_the_servers_created_by_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn-e2e&maxResults=500",
        200,
        r#"{"items":{}}"#,
    );
    let provider = connect_provider_in_namespace(&server, "byocvpn-e2e").await?;

    // When
    provider.list_instances(None).await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "GET".to_string(),
            path: "/compute/v1/projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn-e2e&maxResults=500&%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: String::new(),
        }]
    );
    Ok(())
}
