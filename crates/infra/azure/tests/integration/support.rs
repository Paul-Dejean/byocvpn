use std::sync::Arc;

use async_trait::async_trait;
use byocvpn_azure::{AccessTokenSource, AzureEndpoints, AzureProvider};
use byocvpn_core::{
    cloud_provider::{CapacityMode, SpawnInstanceParams},
    error::{Error, ErrorKind, ErrorPayload, Result},
};
use byocvpn_infra_test_support::ScriptedHttpServer;

#[derive(Debug)]
struct FixedAccessToken;

#[derive(Debug)]
struct RefusedAccessToken;

#[async_trait]
impl AccessTokenSource for FixedAccessToken {
    async fn fetch_access_token(&self) -> Result<String> {
        Ok("test-access-token".to_string())
    }
}

#[async_trait]
impl AccessTokenSource for RefusedAccessToken {
    async fn fetch_access_token(&self) -> Result<String> {
        Err(Error::Remote(ErrorPayload {
            kind: ErrorKind::Authentication,
            message: "the client secret has expired".to_string(),
            detail: None,
            operation: None,
            code: None,
        }))
    }
}

pub fn build_provider(server: &ScriptedHttpServer) -> Result<AzureProvider> {
    AzureProvider::with_endpoints(
        "sub-1".to_string(),
        Arc::new(FixedAccessToken),
        AzureEndpoints::rooted_at(&server.get_url()),
    )
}

pub fn build_provider_with_refused_access_token(
    server: &ScriptedHttpServer,
) -> Result<AzureProvider> {
    AzureProvider::with_endpoints(
        "sub-1".to_string(),
        Arc::new(RefusedAccessToken),
        AzureEndpoints::rooted_at(&server.get_url()),
    )
}

pub const fn build_spawn_params(capacity_mode: CapacityMode) -> SpawnInstanceParams<'static> {
    SpawnInstanceParams {
        region: "westeurope",
        server_private_key: "server-private-key",
        client_public_key: "client-public-key",
        spawn_id: "spawn-1",
        capacity_mode,
    }
}

pub fn script_ready_region(server: &ScriptedHttpServer) {
    script_registered_resource_providers(server);
    script_existing_resource_group(server);
    script_existing_network_security_group(server);
    script_existing_virtual_network(server);
    script_existing_subnet(server);
}

pub fn script_new_public_addresses(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"203.0.113.10"}}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        404,
        r#"{"error":{"code":"ResourceNotFound","message":"Not found."}}"#,
    );
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        200,
        r#"{"properties":{"ipAddress":"2001:db8::10"}}"#,
    );
}

pub fn script_new_network_interface(server: &ScriptedHttpServer) {
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-*-nic?api-version=2024-05-01",
        201,
        "{}",
    );
}

pub fn script_created_virtual_machine(server: &ScriptedHttpServer) {
    server.respond(
        "PUT /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        201,
        "{}",
    );
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Compute/virtualMachines/byocvpn-*?api-version=2024-07-01",
        200,
        r#"{"properties":{"timeCreated":"2026-01-01T00:00:00Z"}}"#,
    );
}

pub fn script_network_clean_up(server: &ScriptedHttpServer) {
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkInterfaces/byocvpn-*-nic?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip4?api-version=2024-05-01",
        200,
        "",
    );
    server.respond(
        "DELETE /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/publicIPAddresses/byocvpn-*-pip6?api-version=2024-05-01",
        200,
        "",
    );
}

pub fn script_registered_resource_providers(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Network?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Compute?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Resources?api-version=2021-04-01",
        200,
        r#"{"registrationState":"Registered"}"#,
    );
}

pub fn script_existing_resource_group(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope?api-version=2021-04-01",
        200,
        r#"{"name":"byocvpn-westeurope","location":"westeurope"}"#,
    );
}

pub fn script_existing_network_security_group(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg?api-version=2024-05-01",
        200,
        r#"{"location":"westeurope","tags":{"created-by":"byocvpn"},"properties":{"securityRules":[{"name":"AllowWireGuard","properties":{"priority":1000,"protocol":"Udp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}},{"name":"AllowHealthEndpoint","properties":{"priority":1001,"protocol":"Tcp","access":"Allow","direction":"Inbound","sourceAddressPrefix":"*","sourcePortRange":"*","destinationAddressPrefix":"*","destinationPortRange":"51820"}}]}}"#,
    );
}

pub fn script_existing_virtual_network(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet?api-version=2024-05-01",
        200,
        r#"{"name":"byocvpn-vnet"}"#,
    );
}

pub fn script_existing_subnet(server: &ScriptedHttpServer) {
    server.respond(
        "GET /subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/virtualNetworks/byocvpn-vnet/subnets/byocvpn-subnet?api-version=2024-05-01",
        200,
        r#"{"properties":{"addressPrefixes":["10.0.0.0/24","fd00::/64"],"networkSecurityGroup":{"id":"/subscriptions/sub-1/resourceGroups/byocvpn-westeurope/providers/Microsoft.Network/networkSecurityGroups/byocvpn-nsg"}}}"#,
    );
}
