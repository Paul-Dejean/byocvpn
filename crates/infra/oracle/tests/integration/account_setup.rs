use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{
    build_provider, script_existing_internet_gateway, script_existing_network,
    script_existing_security_list, script_existing_vcn,
};

#[tokio::test]
async fn creates_the_network_in_the_home_region_of_the_credentials()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-frankfurt-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-frankfurt-1/20160918/vcns",
        200,
        r#"{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}"#,
    );
    let provider = build_provider(&server);

    // When
    provider.run_provision_account_step("setup_vcn").await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-frankfurt-1/20160918/vcns"]
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_internet_gateway_in_the_home_region_of_the_credentials()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-frankfurt-1");
    server.respond(
        "GET /iaas.eu-frankfurt-1/20160918/internetGateways?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-frankfurt-1/20160918/internetGateways",
        200,
        r#"{"id":"ocid1.internetgateway.oc1..gateway"}"#,
    );
    server.respond(
        "GET /iaas.eu-frankfurt-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        r#"{"routeRules":[]}"#,
    );
    server.respond(
        "PUT /iaas.eu-frankfurt-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        "{}",
    );
    let provider = build_provider(&server);

    // When
    provider.run_provision_account_step("setup_igw").await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-frankfurt-1/20160918/internetGateways"]
    );
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_another_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_provision_account_step("region_subnet")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "oracle has no job step with id region_subnet");
    Ok(())
}

#[tokio::test]
async fn creates_nothing_when_the_spawn_job_verifies_a_network_that_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-frankfurt-1");
    script_existing_internet_gateway(&server, "eu-frankfurt-1");
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    script_existing_network(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider
        .run_spawn_step("setup_network", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn repairs_the_region_when_the_spawn_job_finds_its_subnet_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-frankfurt-1");
    script_existing_internet_gateway(&server, "eu-frankfurt-1");
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    script_existing_internet_gateway(&server, "eu-paris-1");
    script_existing_vcn(&server, "eu-paris-1");
    script_existing_security_list(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/subnets?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-subnet",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/subnets",
        200,
        r#"{"id":"ocid1.subnet.oc1..subnet","lifecycleState":"PROVISIONING"}"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_spawn_step("setup_network", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-paris-1/20160918/subnets"]
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_no_spawn_step_other_than_the_network_check()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    provider.run_spawn_step("launch", "eu-paris-1").await?;
    provider
        .run_spawn_step("wireguard_ready", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}
