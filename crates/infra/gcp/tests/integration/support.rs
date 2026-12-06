use byocvpn_core::{
    cloud_provider::{CapacityMode, SpawnInstanceParams},
    error::Result,
    managed_resources::ResourceNamespace,
};
use byocvpn_gcp::{GcpCredentials, GcpEndpoints, GcpProvider};
use byocvpn_infra_test_support::ScriptedHttpServer;

pub async fn connect_provider(server: &ScriptedHttpServer) -> Result<GcpProvider> {
    GcpProvider::connect_with_endpoints(
        GcpCredentials {
            project_id: "example-project".to_string(),
            service_account_json: include_str!("../fixtures/test_service_account.json").to_string(),
        },
        GcpEndpoints::rooted_at(&server.get_url()),
    )
    .await
}

pub async fn connect_provider_in_namespace(
    server: &ScriptedHttpServer,
    namespace_name: &str,
) -> Result<GcpProvider> {
    Ok(connect_provider(server)
        .await?
        .in_namespace(ResourceNamespace::new(namespace_name)?))
}

pub const fn build_spawn_params() -> SpawnInstanceParams<'static> {
    SpawnInstanceParams {
        region: "europe-west9",
        server_private_key: "server-private-key",
        client_public_key: "client-public-key",
        spawn_id: "spawn-1",
        capacity_mode: CapacityMode::OnDemand,
    }
}

pub fn respond_to_compute(
    server: &ScriptedHttpServer,
    method: &str,
    path: &str,
    status: u16,
    body: &str,
) {
    let separator = if path.contains('?') { '&' } else { '?' };
    server.respond(
        &format!("{method} /compute/v1/{path}{separator}%24alt=json&%24apiVersion=2026-09-01"),
        status,
        body,
    );
}

pub fn script_enabled_api(server: &ScriptedHttpServer, api_service: &str) {
    server.respond(
        &format!("GET /serviceusage/v1/projects/example-project/services/{api_service}"),
        200,
        r#"{"state":"ENABLED"}"#,
    );
}

pub fn script_existing_vpc(server: &ScriptedHttpServer) {
    respond_to_compute(
        server,
        "GET",
        "projects/example-project/global/networks/byocvpn-vpc",
        200,
        r#"{"name":"byocvpn-vpc","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/global/networks/byocvpn-vpc"}"#,
    );
}

pub fn script_existing_firewall_rules(server: &ScriptedHttpServer) {
    respond_to_compute(
        server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv4",
        200,
        r#"{"name":"byocvpn-wireguard-ipv4","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["0.0.0.0/0"],"targetTags":["byocvpn"]}"#,
    );
    respond_to_compute(
        server,
        "GET",
        "projects/example-project/global/firewalls/byocvpn-wireguard-ipv6",
        200,
        r#"{"name":"byocvpn-wireguard-ipv6","allowed":[{"IPProtocol":"udp","ports":["51820"]},{"IPProtocol":"tcp","ports":["51820"]}],"sourceRanges":["::/0"],"targetTags":["byocvpn"]}"#,
    );
}

pub fn script_existing_subnet(server: &ScriptedHttpServer, region: &str) {
    respond_to_compute(
        server,
        "GET",
        &format!("projects/example-project/regions/{region}/subnetworks/byocvpn-subnet"),
        200,
        &format!(
            r#"{{"name":"byocvpn-subnet","stackType":"IPV4_IPV6","selfLink":"https://www.googleapis.com/compute/v1/projects/example-project/regions/{region}/subnetworks/byocvpn-subnet"}}"#
        ),
    );
}

pub fn script_boot_image(server: &ScriptedHttpServer) {
    respond_to_compute(
        server,
        "GET",
        "projects/ubuntu-os-cloud/global/images/family/ubuntu-2204-lts",
        200,
        r#"{"name":"ubuntu-2204-jammy-v20260101","selfLink":"https://www.googleapis.com/compute/v1/projects/ubuntu-os-cloud/global/images/ubuntu-2204-jammy-v20260101"}"#,
    );
}
