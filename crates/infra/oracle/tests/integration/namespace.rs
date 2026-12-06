use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_end_to_end_provider, build_provider, build_spawn_params, script_availability_domain,
    script_boot_image, script_existing_end_to_end_network, script_existing_network,
    script_server_addresses,
};

#[tokio::test]
async fn names_and_tags_the_network_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-e2e-vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/vcns",
        200,
        r#"{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        (body.get("displayName"), body.get("freeformTags")),
        (
            Some(&json!("byocvpn-e2e-vcn")),
            Some(&json!({"created-by": "byocvpn-e2e"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_network_when_the_namespace_already_has_one() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-e2e-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn creates_its_own_network_when_only_the_default_namespace_has_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..default","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-e2e-vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/vcns",
        200,
        r#"{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-paris-1/20160918/vcns"]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_internet_gateway_after_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-e2e-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/internetGateways?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/internetGateways",
        200,
        r#"{"id":"ocid1.internetgateway.oc1..gateway"}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        r#"{"routeRules":[]}"#,
    );
    server.respond(
        "PUT /iaas.eu-paris-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        "{}",
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_igw", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        (body.get("displayName"), body.get("freeformTags")),
        (
            Some(&json!("byocvpn-e2e-igw")),
            Some(&json!({"created-by": "byocvpn-e2e"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_security_list_after_the_namespace() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-e2e-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/securityLists?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-e2e-security-list",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/securityLists",
        200,
        r#"{"id":"ocid1.securitylist.oc1..rules"}"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_security_list", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        (body.get("displayName"), body.get("freeformTags")),
        (
            Some(&json!("byocvpn-e2e-security-list")),
            Some(&json!({"created-by": "byocvpn-e2e"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_subnet_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/subnets?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-e2e-subnet",
        200,
        "[]",
    );
    script_existing_end_to_end_network(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/subnets",
        200,
        r#"{"id":"ocid1.subnet.oc1..subnet","lifecycleState":"PROVISIONING"}"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_subnet", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        (body.get("displayName"), body.get("freeformTags")),
        (
            Some(&json!("byocvpn-e2e-subnet")),
            Some(&json!({"created-by": "byocvpn-e2e"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_server_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_end_to_end_network(&server, "eu-paris-1");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_end_to_end_provider(&server)?;

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let launches = server.requests_received_with_method("POST");
    let launch: Value = from_str(&launches.first().ok_or("no launch request")?.body)?;
    assert_eq!(
        (launch.get("displayName"), launch.get("freeformTags")),
        (
            Some(&json!("byocvpn-e2e-server")),
            Some(&json!({"created-by": "byocvpn-e2e", "byocvpn-spawn-id": "spawn-1"}))
        )
    );
    Ok(())
}

#[tokio::test]
async fn does_not_spawn_in_the_network_of_the_default_namespace() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-paris-1");
    server.respond("POST /iaas.eu-paris-1/20160918/vcns", 500, "{}");
    script_boot_image(&server, "eu-paris-1");
    script_availability_domain(&server, "eu-paris-1");
    server.respond(
        "POST /iaas.eu-paris-1/20160918/instances",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances/ocid1.instance.oc1..server",
        200,
        r#"{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e","byocvpn-spawn-id":"spawn-1"}}"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_end_to_end_provider(&server)?;

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(
        server.requests_received_with_body_containing("VM.Standard.A1.Flex"),
        []
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_server_tagged_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"renamed","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e"}}]"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_server_named_after_the_namespace_when_it_has_no_tag()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{}}]"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_of_the_default_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn"}}]"#,
    );
    let provider = build_end_to_end_provider(&server)?;

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_of_another_namespace_when_the_namespace_is_the_default()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-e2e-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn-e2e"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_server_named_after_the_default_namespace_when_it_has_no_tag()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_an_untagged_server_whose_name_only_contains_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"my-byocvpn-server-backup","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}
