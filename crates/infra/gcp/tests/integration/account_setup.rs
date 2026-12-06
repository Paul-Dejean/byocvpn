use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    connect_provider, respond_to_compute, script_enabled_api, script_existing_firewall_rules,
    script_existing_subnet, script_existing_vpc,
};

#[tokio::test]
async fn enables_the_compute_and_billing_apis_when_they_are_disabled()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/cloudbilling.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/cloudbilling.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_api").await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
            "/serviceusage/v1/projects/example-project/services/cloudbilling.googleapis.com:enable"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn enables_no_api_when_both_are_already_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    script_enabled_api(&server, "cloudbilling.googleapis.com");
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_api").await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn enables_the_api_when_the_cloud_reports_no_state_for_it() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        "{}",
    );
    script_enabled_api(&server, "cloudbilling.googleapis.com");
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_api").await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable"]
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_network_without_automatic_subnets_when_the_project_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-vpc",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-vpc",
        200,
        r#"{"name":"byocvpn-vpc","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-vpc"}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/global/networks",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_vpc").await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/compute/v1/projects/example-project/global/networks?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"autoCreateSubnetworks":false,"description":"byocvpn WireGuard VPN network","name":"byocvpn-vpc"}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_network_when_the_project_already_has_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server);
    let provider = connect_provider(&server).await?;

    // When
    provider.run_provision_account_step("setup_vpc").await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_network_has_no_link() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-vpc",
        200,
        r#"{"name":"byocvpn-vpc"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_provision_account_step("setup_vpc")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "VPC is missing selfLink");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_network_creation_ends_with_an_error() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/networks/byocvpn-vpc",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "POST",
        "projects/example-project/global/networks",
        200,
        r#"{"name":"operation-1","status":"DONE","httpErrorStatusCode":403,"httpErrorMessage":"FORBIDDEN","error":{"errors":[{"code":"QUOTA_EXCEEDED","message":"Quota CPUS exceeded"}]}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_provision_account_step("setup_vpc")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "compute.networks.create did not complete: Quota CPUS exceeded (QUOTA_EXCEEDED)"
    );
    Ok(())
}

#[tokio::test]
async fn opens_the_wireguard_port_to_every_ipv4_address_when_the_rule_is_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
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
    let provider = connect_provider(&server).await?;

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
            "name": "byocvpn-wireguard-ipv4",
            "network": "https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-vpc",
            "priority": 1000,
            "sourceRanges": ["0.0.0.0/0"],
            "targetTags": ["byocvpn"]
        })
    );
    Ok(())
}

#[tokio::test]
async fn opens_the_wireguard_port_to_every_ipv6_address_when_the_rule_is_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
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
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.get(1).ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "allowed": [
                {"IPProtocol": "udp", "ports": ["51820"]},
                {"IPProtocol": "tcp", "ports": ["51820"]}
            ],
            "description": "Allow WireGuard UDP and health TCP on 51820 (IPv6) for byocvpn",
            "direction": "INGRESS",
            "name": "byocvpn-wireguard-ipv6",
            "network": "https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-vpc",
            "priority": 1000,
            "sourceRanges": ["::/0"],
            "targetTags": ["byocvpn"]
        })
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_firewall_alone_when_both_rules_are_as_wanted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_firewall_rules(&server);
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("POST"),
            server.requests_received_with_method("PATCH")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_rule_when_its_allowed_ports_were_changed() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["22"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PATCH"),
        [ReceivedRequest {
            method: "PATCH".to_string(),
            path: "/compute/v1/projects/example-project/global/firewalls/byocvpn-wireguard-ipv4?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"direction":"INGRESS","priority":1000,"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_rule_when_its_source_range_was_narrowed() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["198.51.100.0/24"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PATCH"),
        [ReceivedRequest {
            method: "PATCH".to_string(),
            path: "/compute/v1/projects/example-project/global/firewalls/byocvpn-wireguard-ipv4?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"direction":"INGRESS","priority":1000,"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_rule_when_its_target_tag_was_removed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["0.0.0.0/0"],"targetTags":[]}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        &server,
        "PATCH",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"operation-1","status":"DONE"}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_provision_account_step("setup_firewall")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PATCH"),
        [ReceivedRequest {
            method: "PATCH".to_string(),
            path: "/compute/v1/projects/example-project/global/firewalls/byocvpn-wireguard-ipv4?%24alt=json&%24apiVersion=2026-09-01".to_string(),
            body: r#"{"allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"direction":"INGRESS","priority":1000,"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_another_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_provision_account_step("region_subnet")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "gcp has no job step with id region_subnet");
    Ok(())
}

#[tokio::test]
async fn creates_nothing_when_the_spawn_job_verifies_a_network_that_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    script_existing_vpc(&server);
    script_existing_firewall_rules(&server);
    script_existing_subnet(&server, "europe-west9");
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_spawn_step("setup_network", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("POST"),
            server.requests_received_with_method("PATCH")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_subnet_when_the_spawn_job_finds_it_missing() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    script_existing_vpc(&server);
    script_existing_firewall_rules(&server);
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
        "projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet",
        200,
        r#"{"name":"byocvpn-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/europe-west9/subnetworks/byocvpn-subnet"}"#,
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
    provider
        .run_spawn_step("setup_network", "europe-west9")
        .await?;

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
async fn creates_the_firewall_rules_when_the_spawn_job_finds_them_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "compute.googleapis.com");
    script_existing_vpc(&server);
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        404,
        r#"{"error":{"code":404,"message":"The resource was not found","status":"NOT_FOUND"}}"#,
    );
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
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
    script_existing_subnet(&server, "europe-west9");
    let provider = connect_provider(&server).await?;

    // When
    provider
        .run_spawn_step("setup_network", "europe-west9")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/compute/v1/projects/example-project/global/firewalls?%24alt=json&%24apiVersion=2026-09-01",
            "/compute/v1/projects/example-project/global/firewalls?%24alt=json&%24apiVersion=2026-09-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_no_spawn_step_other_than_the_network_check()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    provider.run_spawn_step("launch", "europe-west9").await?;
    provider
        .run_spawn_step("wireguard_ready", "europe-west9")
        .await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}

#[tokio::test]
async fn rejects_a_spawn_step_that_belongs_to_another_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_spawn_step("setup_api", "europe-west9")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "gcp has no job step with id setup_api");
    Ok(())
}

#[tokio::test]
async fn stops_polling_when_the_cloud_refuses_to_enable_the_api() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true,"error":{"code":9,"message":"Billing must be enabled for activation of service compute.googleapis.com"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.run_provision_account_step("setup_api").await);

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/serviceusage/v1/projects/example-project/services/compute.googleapis.com",
            "/serviceusage/v1/operations/enable-1"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_reason_of_the_cloud_when_it_refuses_to_enable_the_api()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true,"error":{"code":9,"message":"Billing must be enabled for activation of service compute.googleapis.com"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_provision_account_step("setup_api")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "service usage operation rejected: Billing must be enabled for activation of service compute.googleapis.com"
    );
    Ok(())
}

#[tokio::test]
async fn stops_polling_when_the_operation_cannot_be_read() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        403,
        r#"{"error":{"code":403,"message":"Permission denied to get the operation","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    drop(provider.run_provision_account_step("setup_api").await);

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/serviceusage/v1/projects/example-project/services/compute.googleapis.com",
            "/serviceusage/v1/operations/enable-1"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_message_of_the_cloud_when_the_operation_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/compute.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/compute.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        403,
        r#"{"error":{"code":403,"message":"Permission denied to get the operation","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .run_provision_account_step("setup_api")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/serviceusage/v1/operations/enable-1 rejected with HTTP 403: Permission denied to get the operation"
    );
    Ok(())
}
