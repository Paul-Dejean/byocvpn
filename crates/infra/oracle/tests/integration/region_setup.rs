use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;
use serde_json::{Value, from_str, json};

use crate::support::{
    build_provider, script_existing_internet_gateway, script_existing_security_list,
    script_existing_subnet, script_existing_vcn,
};

#[tokio::test]
async fn creates_a_dual_stack_network_when_the_region_has_none() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/vcns",
        200,
        r#"{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "compartmentId": "ocid1.tenancy.oc1..example",
            "displayName": "byocvpn-vcn",
            "cidrBlock": "10.0.0.0/16",
            "isIpv6Enabled": true,
            "freeformTags": {"created-by": "byocvpn"}
        })
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_network_when_the_region_already_has_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn creates_a_network_when_the_existing_one_is_being_deleted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"TERMINATING"}]"#,
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/vcns",
        200,
        r#"{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}"#,
    );
    let provider = build_provider(&server);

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
async fn fails_when_the_network_has_no_ipv6_range() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn",
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","lifecycleState":"AVAILABLE"}]"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("region_vcn", "eu-paris-1")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "VCN is missing ipv6CidrBlocks");
    Ok(())
}

#[tokio::test]
async fn creates_an_internet_gateway_when_the_network_has_none() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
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
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_igw", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "compartmentId": "ocid1.tenancy.oc1..example",
            "vcnId": "ocid1.vcn.oc1..vcn",
            "displayName": "byocvpn-igw",
            "isEnabled": true,
            "freeformTags": {"created-by": "byocvpn"}
        })
    );
    Ok(())
}

#[tokio::test]
async fn routes_all_ipv4_and_ipv6_traffic_through_the_internet_gateway_when_the_route_table_is_empty()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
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
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_igw", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no route update")?.body)?;
    assert_eq!(
        body,
        json!({
            "routeRules": [
                {
                    "networkEntityId": "ocid1.internetgateway.oc1..gateway",
                    "destination": "0.0.0.0/0",
                    "destinationType": "CIDR_BLOCK"
                },
                {
                    "networkEntityId": "ocid1.internetgateway.oc1..gateway",
                    "destination": "::/0",
                    "destinationType": "CIDR_BLOCK"
                }
            ]
        })
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_existing_routes_when_it_adds_the_missing_default_route()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/internetGateways?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn",
        200,
        r#"[{"id":"ocid1.internetgateway.oc1..gateway"}]"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        r#"{"routeRules":[{"networkEntityId":"ocid1.natgateway.oc1..other","destination":"0.0.0.0/0","destinationType":"CIDR_BLOCK"}]}"#,
    );
    server.respond(
        "PUT /iaas.eu-paris-1/20160918/routeTables/ocid1.routetable.oc1..routes",
        200,
        "{}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_igw", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no route update")?.body)?;
    assert_eq!(
        body,
        json!({
            "routeRules": [
                {
                    "networkEntityId": "ocid1.natgateway.oc1..other",
                    "destination": "0.0.0.0/0",
                    "destinationType": "CIDR_BLOCK"
                },
                {
                    "networkEntityId": "ocid1.internetgateway.oc1..gateway",
                    "destination": "::/0",
                    "destinationType": "CIDR_BLOCK"
                }
            ]
        })
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_internet_gateway_when_the_network_already_has_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    script_existing_internet_gateway(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_igw", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn opens_only_the_wireguard_port_to_the_internet_when_it_creates_the_security_list()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/securityLists?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-security-list",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/securityLists",
        200,
        r#"{"id":"ocid1.securitylist.oc1..rules"}"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_list", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body.get("ingressSecurityRules"),
        Some(&json!([
            {
                "protocol": "17",
                "source": "0.0.0.0/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "udpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "6",
                "source": "0.0.0.0/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "tcpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "17",
                "source": "::/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "udpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "6",
                "source": "::/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "tcpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            }
        ]))
    );
    Ok(())
}

#[tokio::test]
async fn allows_all_outgoing_traffic_when_it_creates_the_security_list()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/securityLists?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-security-list",
        200,
        "[]",
    );
    server.respond(
        "POST /iaas.eu-paris-1/20160918/securityLists",
        200,
        r#"{"id":"ocid1.securitylist.oc1..rules"}"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_list", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body.get("egressSecurityRules"),
        Some(&json!([
            {
                "protocol": "all",
                "destination": "0.0.0.0/0",
                "destinationType": "CIDR_BLOCK",
                "isStateless": false
            },
            {
                "protocol": "all",
                "destination": "::/0",
                "destinationType": "CIDR_BLOCK",
                "isStateless": false
            }
        ]))
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_security_list_alone_when_it_already_has_every_rule()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    script_existing_security_list(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_list", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("POST"),
            server.requests_received_with_method("PUT")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn restores_every_rule_when_the_security_list_lost_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/securityLists?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-security-list",
        200,
        r#"[{"id":"ocid1.securitylist.oc1..rules","ingressSecurityRules":[],"egressSecurityRules":[{"protocol":"all","destination":"0.0.0.0/0","destinationType":"CIDR_BLOCK","isStateless":false},{"protocol":"all","destination":"::/0","destinationType":"CIDR_BLOCK","isStateless":false}]}]"#,
    );
    server.respond(
        "PUT /iaas.eu-paris-1/20160918/securityLists/ocid1.securitylist.oc1..rules",
        200,
        "{}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_list", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("PUT");
    let body: Value = from_str(&requests.first().ok_or("no update request")?.body)?;
    assert_eq!(
        body.get("ingressSecurityRules"),
        Some(&json!([
            {
                "protocol": "17",
                "source": "0.0.0.0/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "udpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "6",
                "source": "0.0.0.0/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "tcpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "17",
                "source": "::/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "udpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            },
            {
                "protocol": "6",
                "source": "::/0",
                "sourceType": "CIDR_BLOCK",
                "isStateless": false,
                "tcpOptions": {"destinationPortRange": {"min": 51820, "max": 51820}}
            }
        ]))
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_subnet_with_the_first_ipv6_block_of_the_network_when_there_is_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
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
        .run_enable_region_step("region_subnet", "eu-paris-1")
        .await?;

    // Then
    let requests = server.requests_received_with_method("POST");
    let body: Value = from_str(&requests.first().ok_or("no creation request")?.body)?;
    assert_eq!(
        body,
        json!({
            "compartmentId": "ocid1.tenancy.oc1..example",
            "vcnId": "ocid1.vcn.oc1..vcn",
            "displayName": "byocvpn-subnet",
            "cidrBlock": "10.0.0.0/24",
            "securityListIds": ["ocid1.securitylist.oc1..rules"],
            "routeTableId": "ocid1.routetable.oc1..routes",
            "freeformTags": {"created-by": "byocvpn"},
            "ipv6CidrBlocks": ["2603:c020:4000:a100::/64"]
        })
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_subnet_when_the_network_already_has_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    script_existing_security_list(&server, "eu-paris-1");
    script_existing_subnet(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnet", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        (
            server.requests_received_with_method("POST"),
            server.requests_received_with_method("PUT")
        ),
        (Vec::new(), Vec::new())
    );
    Ok(())
}

#[tokio::test]
async fn attaches_the_security_list_when_the_subnet_uses_another_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vcn(&server, "eu-paris-1");
    script_existing_security_list(&server, "eu-paris-1");
    server.respond(
        "GET /iaas.eu-paris-1/20160918/subnets?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-subnet",
        200,
        r#"[{"id":"ocid1.subnet.oc1..subnet","lifecycleState":"AVAILABLE","securityListIds":["ocid1.securitylist.oc1..default"]}]"#,
    );
    server.respond(
        "PUT /iaas.eu-paris-1/20160918/subnets/ocid1.subnet.oc1..subnet",
        200,
        "{}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnet", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("PUT"),
        [ReceivedRequest {
            method: "PUT".to_string(),
            path: "/iaas.eu-paris-1/20160918/subnets/ocid1.subnet.oc1..subnet".to_string(),
            body: r#"{"securityListIds":["ocid1.securitylist.oc1..rules"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn subscribes_the_tenancy_to_the_region_when_it_is_not_subscribed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-frankfurt-1","status":"READY"}]"#,
    );
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-frankfurt-1","status":"READY"},{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        200,
        r#"[{"name":"eu-frankfurt-1","key":"FRA"},{"name":"eu-paris-1","key":"CDG"}]"#,
    );
    server.respond(
        "POST /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        "{}",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subscribe", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions".to_string(),
            body: r#"{"regionKey":"CDG"}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn waits_without_subscribing_again_when_the_subscription_is_in_progress()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"IN_PROGRESS"}]"#,
    );
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subscribe", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn does_not_treat_the_region_as_ready_when_its_subscription_is_in_progress()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"IN_PROGRESS"}]"#,
    );
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subscribe", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
            "/identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn does_not_subscribe_again_when_the_region_is_ready() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subscribe", "eu-paris-1")
        .await?;

    // Then
    assert_eq!(server.requests_received_with_method("POST"), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_does_not_exist() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        "[]",
    );
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/regions",
        200,
        r#"[{"name":"eu-frankfurt-1","key":"FRA"}]"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("region_subscribe", "eu-nowhere-1")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "region eu-nowhere-1 not found");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_another_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("launch", "eu-paris-1")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "oracle has no job step with id launch");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("reticulate_splines", "eu-paris-1")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "oracle has no job step with id reticulate_splines");
    Ok(())
}
