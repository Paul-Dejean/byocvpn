use byocvpn_aws::{AwsCredentials, AwsEndpoints, AwsProvider};
use byocvpn_core::cloud_provider::{CapacityMode, SpawnInstanceParams};
use byocvpn_infra_test_support::ScriptedHttpServer;
use url::form_urlencoded::parse as parse_form;

pub fn build_credentials() -> AwsCredentials {
    AwsCredentials {
        access_key_id: "AKIAIOSFODNN7EXAMPLE".to_string(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string(),
    }
}

pub fn build_provider(server: &ScriptedHttpServer) -> AwsProvider {
    AwsProvider::with_endpoints(
        build_credentials(),
        AwsEndpoints::rooted_at(&server.get_url()),
    )
}

pub const fn build_spawn_params() -> SpawnInstanceParams<'static> {
    SpawnInstanceParams {
        region: "eu-west-3",
        server_private_key: "server-private-key",
        client_public_key: "client-public-key",
        spawn_id: "spawn-1",
        capacity_mode: CapacityMode::OnDemand,
    }
}

pub fn script_existing_vpc(server: &ScriptedHttpServer, region: &str) {
    server.respond_when_body_contains(
        &format!("POST /ec2.{region}/"),
        "Action=DescribeVpcs&",
        200,
        "<DescribeVpcsResponse><vpcSet><item><vpcId>vpc-1</vpcId><ipv6CidrBlockAssociationSet><item><ipv6CidrBlock>2a05:d012:abc:de00::/56</ipv6CidrBlock></item></ipv6CidrBlockAssociationSet></item></vpcSet></DescribeVpcsResponse>",
    );
}

pub fn script_existing_internet_gateway(server: &ScriptedHttpServer, region: &str) {
    server.respond_when_body_contains(
        &format!("POST /ec2.{region}/"),
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet><item><destinationCidrBlock>0.0.0.0/0</destinationCidrBlock><gatewayId>igw-1</gatewayId></item><item><destinationIpv6CidrBlock>::/0</destinationIpv6CidrBlock><gatewayId>igw-1</gatewayId></item></routeSet></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        &format!("POST /ec2.{region}/"),
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet><item><internetGatewayId>igw-1</internetGatewayId></item></internetGatewaySet></DescribeInternetGatewaysResponse>",
    );
}

pub fn script_network_without_internet_gateway(server: &ScriptedHttpServer, region: &str) {
    let ec2 = format!("POST /ec2.{region}/");
    script_existing_vpc(server, region);
    server.respond_when_body_contains(
        &ec2,
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet/></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet/></DescribeInternetGatewaysResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=CreateInternetGateway&",
        200,
        "<CreateInternetGatewayResponse><internetGateway><internetGatewayId>igw-1</internetGatewayId></internetGateway></CreateInternetGatewayResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=AttachInternetGateway&",
        200,
        "<AttachInternetGatewayResponse><return>true</return></AttachInternetGatewayResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=CreateTags&",
        200,
        "<CreateTagsResponse><return>true</return></CreateTagsResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=CreateRoute&",
        200,
        "<CreateRouteResponse><return>true</return></CreateRouteResponse>",
    );
}

pub fn script_existing_subnet(server: &ScriptedHttpServer, region: &str) {
    server.respond_when_body_contains(
        &format!("POST /ec2.{region}/"),
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet><item><subnetId>subnet-1</subnetId></item></subnetSet></DescribeSubnetsResponse>",
    );
}

pub fn script_subnet_creation(server: &ScriptedHttpServer, region: &str) {
    let ec2 = format!("POST /ec2.{region}/");
    server.respond_when_body_contains(
        &ec2,
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo><item><zoneName>eu-west-3a</zoneName></item></availabilityZoneInfo></DescribeAvailabilityZonesResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=CreateSubnet&",
        200,
        "<CreateSubnetResponse><subnet><subnetId>subnet-1</subnetId></subnet></CreateSubnetResponse>",
    );
    server.respond_when_body_contains(
        &ec2,
        "Action=ModifySubnetAttribute&",
        200,
        "<ModifySubnetAttributeResponse><return>true</return></ModifySubnetAttributeResponse>",
    );
}

pub fn script_existing_security_group(server: &ScriptedHttpServer, region: &str) {
    server.respond_when_body_contains(
        &format!("POST /ec2.{region}/"),
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo><item><groupId>sg-1</groupId><ipPermissions><item><ipProtocol>udp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item><item><ipProtocol>tcp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item></ipPermissions></item></securityGroupInfo></DescribeSecurityGroupsResponse>",
    );
}

pub fn script_existing_network(server: &ScriptedHttpServer, region: &str) {
    script_existing_vpc(server, region);
    script_existing_internet_gateway(server, region);
    script_existing_subnet(server, region);
    script_existing_security_group(server, region);
}

pub fn script_boot_image(server: &ScriptedHttpServer, region: &str) {
    server.respond(
        &format!("POST /ssm.{region}/"),
        200,
        r#"{"Parameter":{"Name":"/aws/service/ami-amazon-linux-latest/al2023-ami-kernel-default-x86_64","Value":"ami-0123456789abcdef0"}}"#,
    );
}

pub fn decode_form(body: &str) -> Vec<String> {
    let mut fields: Vec<String> = parse_form(body.as_bytes())
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    fields.sort();
    fields
}

pub fn select_fields(form: &[String], name_prefixes: &[&str]) -> Vec<String> {
    form.iter()
        .filter(|field| {
            name_prefixes
                .iter()
                .any(|name_prefix| field.starts_with(name_prefix))
        })
        .cloned()
        .collect()
}

pub fn read_changing_actions(server: &ScriptedHttpServer) -> Vec<String> {
    server
        .requests_received()
        .iter()
        .filter_map(|request| {
            decode_form(&request.body)
                .iter()
                .find_map(|field| field.strip_prefix("Action="))
                .map(ToString::to_string)
        })
        .filter(|action| !action.starts_with("Describe"))
        .collect()
}

pub fn read_ingress_rules(body: &str) -> Vec<String> {
    let form = decode_form(body);
    let mut rules: Vec<String> = form
        .iter()
        .filter_map(|field| {
            let (name, cidr) = field.split_once('=')?;
            let permission = name
                .strip_suffix(".IpRanges.1.CidrIp")
                .or_else(|| name.strip_suffix(".Ipv6Ranges.1.CidrIpv6"))?;
            let protocol = find_field(&form, &format!("{permission}.IpProtocol"))?;
            let from_port = find_field(&form, &format!("{permission}.FromPort"))?;
            let to_port = find_field(&form, &format!("{permission}.ToPort"))?;
            Some(format!("{protocol} {from_port}-{to_port} {cidr}"))
        })
        .collect();
    rules.sort();
    rules
}

fn find_field<'form>(form: &'form [String], name: &str) -> Option<&'form str> {
    form.iter()
        .filter_map(|field| field.split_once('='))
        .find(|(field_name, _)| *field_name == name)
        .map(|(_, value)| value)
}
