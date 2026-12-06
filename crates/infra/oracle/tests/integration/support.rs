use byocvpn_core::{
    cloud_provider::{CapacityMode, SpawnInstanceParams},
    error::Result,
    managed_resources::ResourceNamespace,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use byocvpn_oracle::{OracleCredentials, OracleEndpoints, OracleProvider};

pub fn build_provider(server: &ScriptedHttpServer) -> OracleProvider {
    OracleProvider::with_endpoints(
        OracleCredentials {
            tenancy_ocid: "ocid1.tenancy.oc1..example".to_string(),
            user_ocid: "ocid1.user.oc1..example".to_string(),
            fingerprint: "aa:bb:cc:dd".to_string(),
            private_key_pem: include_str!("../fixtures/test_signing_key.pem").to_string(),
            region: "eu-frankfurt-1".to_string(),
        },
        OracleEndpoints::rooted_at(&server.get_url()),
    )
}

pub fn build_end_to_end_provider(server: &ScriptedHttpServer) -> Result<OracleProvider> {
    Ok(build_provider(server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?))
}

pub const fn build_spawn_params() -> SpawnInstanceParams<'static> {
    SpawnInstanceParams {
        region: "eu-paris-1",
        server_private_key: "server-private-key",
        client_public_key: "client-public-key",
        spawn_id: "spawn-1",
        capacity_mode: CapacityMode::OnDemand,
    }
}

pub fn script_existing_vcn(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/vcns?compartmentId=ocid1.tenancy.oc1..example&displayName=byocvpn-vcn"
        ),
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
}

pub fn script_existing_internet_gateway(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/internetGateways?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn"
        ),
        200,
        r#"[{"id":"ocid1.internetgateway.oc1..gateway"}]"#,
    );
    let route_table = format!("/iaas.{region}/20160918/routeTables/ocid1.routetable.oc1..routes");
    server.respond(
        &format!("GET {route_table}"),
        200,
        r#"{"routeRules":[{"networkEntityId":"ocid1.internetgateway.oc1..gateway","destination":"0.0.0.0/0","destinationType":"CIDR_BLOCK"},{"networkEntityId":"ocid1.internetgateway.oc1..gateway","destination":"::/0","destinationType":"CIDR_BLOCK"}]}"#,
    );
    server.respond(&format!("PUT {route_table}"), 200, "{}");
}

pub fn script_existing_security_list(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/securityLists?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-security-list"
        ),
        200,
        r#"[{"id":"ocid1.securitylist.oc1..rules","ingressSecurityRules":[{"protocol":"17","source":"0.0.0.0/0","sourceType":"CIDR_BLOCK","isStateless":false,"udpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"6","source":"0.0.0.0/0","sourceType":"CIDR_BLOCK","isStateless":false,"tcpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"17","source":"::/0","sourceType":"CIDR_BLOCK","isStateless":false,"udpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"6","source":"::/0","sourceType":"CIDR_BLOCK","isStateless":false,"tcpOptions":{"destinationPortRange":{"min":51820,"max":51820}}}],"egressSecurityRules":[{"protocol":"all","destination":"0.0.0.0/0","destinationType":"CIDR_BLOCK","isStateless":false},{"protocol":"all","destination":"::/0","destinationType":"CIDR_BLOCK","isStateless":false}]}]"#,
    );
}

pub fn script_existing_subnet(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/subnets?compartmentId=ocid1.tenancy.oc1..example&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-subnet"
        ),
        200,
        r#"[{"id":"ocid1.subnet.oc1..subnet","lifecycleState":"AVAILABLE","securityListIds":["ocid1.securitylist.oc1..rules"]}]"#,
    );
}

pub fn script_existing_network(server: &ScriptedHttpServer, region: &str) {
    script_existing_vcn(server, region);
    script_existing_internet_gateway(server, region);
    script_existing_security_list(server, region);
    script_existing_subnet(server, region);
}

pub fn script_boot_image(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/images?compartmentId=ocid1.tenancy.oc1..example&operatingSystem=Canonical+Ubuntu&operatingSystemVersion=22.04&shape=VM.Standard.A1.Flex&lifecycleState=AVAILABLE"
        ),
        200,
        r#"[{"id":"ocid1.image.oc1..ubuntu"}]"#,
    );
}

pub fn script_availability_domain(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /identity.{region}/20160918/availabilityDomains?compartmentId=ocid1.tenancy.oc1..example"
        ),
        200,
        r#"[{"name":"abCD:EU-PARIS-1-AD-1"},{"name":"abCD:EU-PARIS-1-AD-2"}]"#,
    );
}

pub fn script_server_addresses(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!(
            "GET /iaas.{region}/20160918/vnicAttachments?compartmentId=ocid1.tenancy.oc1..example&instanceId=ocid1.instance.oc1..server"
        ),
        200,
        r#"[{"vnicId":"ocid1.vnic.oc1..interface"}]"#,
    );
    server.respond(
        &format!("GET /iaas.{region}/20160918/vnics/ocid1.vnic.oc1..interface"),
        200,
        r#"{"publicIp":"203.0.113.10","ipv6Addresses":["2603:c020:4000:a100::10"]}"#,
    );
}

pub fn script_existing_end_to_end_network(server: &ScriptedHttpServer, region: &str) {
    let core = format!("GET /iaas.{region}/20160918");
    let tenancy = "compartmentId=ocid1.tenancy.oc1..example";
    server.respond(
        &format!("{core}/vcns?{tenancy}&displayName=byocvpn-e2e-vcn"),
        200,
        r#"[{"id":"ocid1.vcn.oc1..vcn","defaultRouteTableId":"ocid1.routetable.oc1..routes","ipv6CidrBlocks":["2603:c020:4000:a100::/56"],"lifecycleState":"AVAILABLE"}]"#,
    );
    script_existing_internet_gateway(server, region);
    server.respond(
        &format!(
            "{core}/securityLists?{tenancy}&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-e2e-security-list"
        ),
        200,
        r#"[{"id":"ocid1.securitylist.oc1..rules","ingressSecurityRules":[{"protocol":"17","source":"0.0.0.0/0","sourceType":"CIDR_BLOCK","isStateless":false,"udpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"6","source":"0.0.0.0/0","sourceType":"CIDR_BLOCK","isStateless":false,"tcpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"17","source":"::/0","sourceType":"CIDR_BLOCK","isStateless":false,"udpOptions":{"destinationPortRange":{"min":51820,"max":51820}}},{"protocol":"6","source":"::/0","sourceType":"CIDR_BLOCK","isStateless":false,"tcpOptions":{"destinationPortRange":{"min":51820,"max":51820}}}],"egressSecurityRules":[{"protocol":"all","destination":"0.0.0.0/0","destinationType":"CIDR_BLOCK","isStateless":false},{"protocol":"all","destination":"::/0","destinationType":"CIDR_BLOCK","isStateless":false}]}]"#,
    );
    server.respond(
        &format!(
            "{core}/subnets?{tenancy}&vcnId=ocid1.vcn.oc1..vcn&displayName=byocvpn-e2e-subnet"
        ),
        200,
        r#"[{"id":"ocid1.subnet.oc1..subnet","lifecycleState":"AVAILABLE","securityListIds":["ocid1.securitylist.oc1..rules"]}]"#,
    );
}
