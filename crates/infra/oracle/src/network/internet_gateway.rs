use byocvpn_core::managed_resources::{ANY_IPV4_CIDR, ANY_IPV6_CIDR};
use tracing::{debug, info};

use crate::{
    client::OciClient,
    error::Result,
    models::{
        CreateInternetGatewayRequest, InternetGatewayResponse, RouteRule, RouteTableResponse,
        UpdateRouteTableRequest,
    },
    network::vcn::Vcn,
};

const INTERNET_GATEWAY_NAME_SUFFIX: &str = "igw";
const CIDR_BLOCK_DESTINATION_TYPE: &str = "CIDR_BLOCK";

pub async fn ensure_internet_gateway(client: &OciClient, vcn: &Vcn) -> Result<String> {
    let internet_gateway_id = match get_internet_gateway(client, vcn).await? {
        Some(existing_id) => existing_id,
        None => create_internet_gateway(client, vcn).await?,
    };
    ensure_default_routes(client, vcn, &internet_gateway_id).await?;
    Ok(internet_gateway_id)
}

async fn get_internet_gateway(client: &OciClient, vcn: &Vcn) -> Result<Option<String>> {
    let url = client.build_core_url(&format!(
        "/internetGateways?compartmentId={}&vcnId={}",
        client.get_compartment_ocid(),
        vcn.id
    ));
    let gateways: Vec<InternetGatewayResponse> = client.get(&url).await?;
    Ok(gateways.into_iter().next().map(|gateway| gateway.id))
}

async fn create_internet_gateway(client: &OciClient, vcn: &Vcn) -> Result<String> {
    let body = CreateInternetGatewayRequest {
        compartment_id: client.get_compartment_ocid().to_string(),
        vcn_id: vcn.id.clone(),
        display_name: client
            .get_namespace()
            .build_resource_name(INTERNET_GATEWAY_NAME_SUFFIX),
        is_enabled: true,
        freeform_tags: client.get_namespace().build_managed_tags(),
    };
    let gateway: InternetGatewayResponse = client
        .post(&client.build_core_url("/internetGateways"), &body)
        .await?;
    info!(internet_gateway_id = %gateway.id, "internet gateway created");
    Ok(gateway.id)
}

async fn ensure_default_routes(
    client: &OciClient,
    vcn: &Vcn,
    internet_gateway_id: &str,
) -> Result<()> {
    let url = client.build_core_url(&format!("/routeTables/{}", vcn.default_route_table_id));
    let current: RouteTableResponse = client.get(&url).await?;
    let mut route_rules = current.route_rules;

    let mut wanted_destinations = vec![ANY_IPV4_CIDR];
    if vcn.has_ipv6() {
        wanted_destinations.push(ANY_IPV6_CIDR);
    }
    for destination in wanted_destinations {
        if !route_rules
            .iter()
            .any(|rule| rule.destination == destination)
        {
            route_rules.push(RouteRule {
                network_entity_id: internet_gateway_id.to_string(),
                destination: destination.to_string(),
                destination_type: CIDR_BLOCK_DESTINATION_TYPE.to_string(),
            });
        }
    }

    client
        .put(&url, &UpdateRouteTableRequest { route_rules })
        .await?;
    debug!(route_table_id = %vcn.default_route_table_id, "default routes ensured");
    Ok(())
}
