use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{
    build_provider, decode_form, read_changing_actions, read_ingress_rules,
    script_existing_internet_gateway, script_existing_network, script_existing_security_group,
    script_existing_subnet, script_existing_vpc, script_network_without_internet_gateway,
    script_subnet_creation,
};

#[tokio::test]
async fn creates_a_dual_stack_network_when_the_region_has_none() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeVpcs&",
        200,
        "<DescribeVpcsResponse><vpcSet/></DescribeVpcsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateVpc&",
        200,
        "<CreateVpcResponse><vpc><vpcId>vpc-1</vpcId></vpc></CreateVpcResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_vpc", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateVpc&");
    let form = decode_form(&requests.first().ok_or("no creation request")?.body);
    assert_eq!(
        form,
        [
            "Action=CreateVpc",
            "AmazonProvidedIpv6CidrBlock=true",
            "CidrBlock=10.0.0.0/16",
            "TagSpecification.1.ResourceType=vpc",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-vpc",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_network_when_the_region_already_has_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_vpc", "eu-west-3")
        .await?;

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn fails_when_the_created_network_has_no_id() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeVpcs&",
        200,
        "<DescribeVpcsResponse><vpcSet/></DescribeVpcsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateVpc&",
        200,
        "<CreateVpcResponse><vpc/></CreateVpcResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("setup_vpc", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "VPC is missing vpcId");
    Ok(())
}

#[tokio::test]
async fn attaches_a_new_internet_gateway_to_the_network_when_it_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_network_without_internet_gateway(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=AttachInternetGateway&");
    let form = decode_form(&requests.first().ok_or("no attachment request")?.body);
    assert_eq!(
        form,
        [
            "Action=AttachInternetGateway",
            "InternetGatewayId=igw-1",
            "Version=2016-11-15",
            "VpcId=vpc-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn routes_all_ipv4_and_ipv6_traffic_through_the_new_internet_gateway()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_network_without_internet_gateway(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=CreateRoute&")
            .iter()
            .map(|request| decode_form(&request.body))
            .collect::<Vec<Vec<String>>>(),
        [
            vec![
                "Action=CreateRoute",
                "DestinationCidrBlock=0.0.0.0/0",
                "GatewayId=igw-1",
                "RouteTableId=rtb-1",
                "Version=2016-11-15",
            ],
            vec![
                "Action=CreateRoute",
                "DestinationIpv6CidrBlock=::/0",
                "GatewayId=igw-1",
                "RouteTableId=rtb-1",
                "Version=2016-11-15",
            ],
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_route_table_and_the_internet_gateway_after_the_app_when_it_creates_the_gateway()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_network_without_internet_gateway(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=CreateTags&")
            .iter()
            .map(|request| decode_form(&request.body))
            .collect::<Vec<Vec<String>>>(),
        [
            vec![
                "Action=CreateTags",
                "ResourceId.1=rtb-1",
                "Tag.1.Key=Name",
                "Tag.1.Value=byocvpn-main-route-table",
                "Tag.2.Key=created-by",
                "Tag.2.Value=byocvpn",
                "Version=2016-11-15",
            ],
            vec![
                "Action=CreateTags",
                "ResourceId.1=igw-1",
                "Tag.1.Key=Name",
                "Tag.1.Value=byocvpn-igw",
                "Tag.2.Key=created-by",
                "Tag.2.Value=byocvpn",
                "Version=2016-11-15",
            ],
        ]
    );
    Ok(())
}

#[tokio::test]
async fn changes_nothing_when_the_internet_gateway_already_routes_all_traffic()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    script_existing_internet_gateway(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn restores_the_default_routes_when_the_existing_internet_gateway_lost_them()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet/></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet><item><internetGatewayId>igw-1</internetGatewayId></item></internetGatewaySet></DescribeInternetGatewaysResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateRoute&",
        200,
        "<CreateRouteResponse><return>true</return></CreateRouteResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        read_changing_actions(&server),
        ["CreateRoute", "CreateRoute"]
    );
    Ok(())
}

#[tokio::test]
async fn restores_the_default_routes_when_only_the_ipv4_route_is_left()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet><item><destinationCidrBlock>0.0.0.0/0</destinationCidrBlock><gatewayId>igw-1</gatewayId></item></routeSet></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet><item><internetGatewayId>igw-1</internetGatewayId></item></internetGatewaySet></DescribeInternetGatewaysResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateRoute&",
        200,
        "<CreateRouteResponse><return>true</return></CreateRouteResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        read_changing_actions(&server),
        ["CreateRoute", "CreateRoute"]
    );
    Ok(())
}

#[tokio::test]
async fn succeeds_when_the_default_routes_were_added_by_someone_else_meanwhile()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet/></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet><item><internetGatewayId>igw-1</internetGatewayId></item></internetGatewaySet></DescribeInternetGatewaysResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateRoute&",
        400,
        "<Response><Errors><Error><Code>RouteAlreadyExists</Code><Message>The route identified by 0.0.0.0/0 already exists.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let outcome = provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn fails_when_a_default_route_cannot_be_added() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-1</routeTableId><associationSet><item><main>true</main></item></associationSet><routeSet/></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInternetGateways&",
        200,
        "<DescribeInternetGatewaysResponse><internetGatewaySet><item><internetGatewayId>igw-1</internetGatewayId></item></internetGatewaySet></DescribeInternetGatewaysResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateRoute&",
        400,
        "<Response><Errors><Error><Code>RouteLimitExceeded</Code><Message>The maximum number of routes has been reached.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:CreateRoute rejected with RouteLimitExceeded: The maximum number of routes has been reached."
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_network_has_no_main_route_table() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeRouteTables&",
        200,
        "<DescribeRouteTablesResponse><routeTableSet><item><routeTableId>rtb-2</routeTableId><associationSet><item><main>false</main></item></associationSet></item></routeTableSet></DescribeRouteTablesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("setup_igw", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "virtual private cloud vpc-1 has no main route table"
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_subnet_in_the_first_zone_with_the_first_ipv6_block_of_the_network()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo><item><zoneName>eu-west-3a</zoneName></item><item><zoneName>eu-west-3b</zoneName></item></availabilityZoneInfo></DescribeAvailabilityZonesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSubnet&",
        200,
        "<CreateSubnetResponse><subnet><subnetId>subnet-1</subnetId></subnet></CreateSubnetResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=ModifySubnetAttribute&",
        200,
        "<ModifySubnetAttributeResponse><return>true</return></ModifySubnetAttributeResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateSubnet&");
    let form = decode_form(&requests.first().ok_or("no creation request")?.body);
    assert_eq!(
        form,
        [
            "Action=CreateSubnet",
            "AvailabilityZone=eu-west-3a",
            "CidrBlock=10.0.0.0/24",
            "Ipv6CidrBlock=2a05:d012:abc:de00::/64",
            "TagSpecification.1.ResourceType=subnet",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-subnet",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn",
            "Version=2016-11-15",
            "VpcId=vpc-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn gives_public_ipv4_and_ipv6_addresses_to_servers_launched_in_the_new_subnet()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo><item><zoneName>eu-west-3a</zoneName></item><item><zoneName>eu-west-3b</zoneName></item></availabilityZoneInfo></DescribeAvailabilityZonesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSubnet&",
        200,
        "<CreateSubnetResponse><subnet><subnetId>subnet-1</subnetId></subnet></CreateSubnetResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=ModifySubnetAttribute&",
        200,
        "<ModifySubnetAttributeResponse><return>true</return></ModifySubnetAttributeResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=ModifySubnetAttribute&")
            .iter()
            .map(|request| decode_form(&request.body))
            .collect::<Vec<Vec<String>>>(),
        [
            vec![
                "Action=ModifySubnetAttribute",
                "MapPublicIpOnLaunch.Value=true",
                "SubnetId=subnet-1",
                "Version=2016-11-15",
            ],
            vec![
                "Action=ModifySubnetAttribute",
                "AssignIpv6AddressOnCreation.Value=true",
                "SubnetId=subnet-1",
                "Version=2016-11-15",
            ],
        ]
    );
    Ok(())
}

#[tokio::test]
async fn creates_no_subnet_when_the_network_already_has_the_subnet_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    script_existing_subnet(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn looks_for_the_subnet_named_by_the_app_in_the_network_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    script_existing_subnet(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeSubnets&");
    let form = decode_form(&requests.first().ok_or("no subnet lookup")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeSubnets",
            "Filter.1.Name=vpc-id",
            "Filter.1.Value.1=vpc-1",
            "Filter.2.Name=tag:Name",
            "Filter.2.Value.1=byocvpn-subnet",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_subnet_of_the_app_when_the_network_only_has_a_subnet_of_someone_else()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Value.1=byocvpn-subnet",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet><item><subnetId>subnet-of-someone-else</subnetId></item></subnetSet></DescribeSubnetsResponse>",
    );
    script_subnet_creation(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        read_changing_actions(&server),
        [
            "CreateSubnet",
            "ModifySubnetAttribute",
            "ModifySubnetAttribute"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_availability_zone() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo/></DescribeAvailabilityZonesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "no availability zones found in the region");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_network_has_no_ipv6_range() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeVpcs&",
        200,
        "<DescribeVpcsResponse><vpcSet><item><vpcId>vpc-1</vpcId></item></vpcSet></DescribeVpcsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo><item><zoneName>eu-west-3a</zoneName></item></availabilityZoneInfo></DescribeAvailabilityZonesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "virtual private cloud vpc-1 has no IPv6 CIDR block"
    );
    Ok(())
}

#[tokio::test]
async fn creates_the_security_group_of_the_app_in_the_network_when_there_is_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo/></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSecurityGroup&",
        200,
        "<CreateSecurityGroupResponse><groupId>sg-1</groupId></CreateSecurityGroupResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=AuthorizeSecurityGroupIngress&",
        200,
        "<AuthorizeSecurityGroupIngressResponse><return>true</return></AuthorizeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateSecurityGroup&");
    let form = decode_form(&requests.first().ok_or("no creation request")?.body);
    assert_eq!(
        form,
        [
            "Action=CreateSecurityGroup",
            "GroupDescription=BYOC VPN server",
            "GroupName=byocvpn-security-group",
            "TagSpecification.1.ResourceType=security-group",
            "TagSpecification.1.Tag.1.Key=created-by",
            "TagSpecification.1.Tag.1.Value=byocvpn",
            "Version=2016-11-15",
            "VpcId=vpc-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn opens_only_the_wireguard_port_to_the_internet_when_it_creates_the_security_group()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo/></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSecurityGroup&",
        200,
        "<CreateSecurityGroupResponse><groupId>sg-1</groupId></CreateSecurityGroupResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=AuthorizeSecurityGroupIngress&",
        200,
        "<AuthorizeSecurityGroupIngressResponse><return>true</return></AuthorizeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests =
        server.requests_received_with_body_containing("Action=AuthorizeSecurityGroupIngress&");
    let rules = read_ingress_rules(&requests.first().ok_or("no rule request")?.body);
    assert_eq!(
        rules,
        [
            "tcp 51820-51820 0.0.0.0/0",
            "tcp 51820-51820 ::/0",
            "udp 51820-51820 0.0.0.0/0",
            "udp 51820-51820 ::/0",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn changes_nothing_when_the_security_group_already_has_exactly_the_wireguard_rules()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    script_existing_security_group(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn looks_for_the_security_group_of_the_app_in_the_network_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    script_existing_security_group(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeSecurityGroups&");
    let form = decode_form(&requests.first().ok_or("no security group lookup")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeSecurityGroups",
            "Filter.1.Name=group-name",
            "Filter.1.Value.1=byocvpn-security-group",
            "Filter.2.Name=vpc-id",
            "Filter.2.Value.1=vpc-1",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn creates_a_security_group_when_the_only_one_with_that_name_is_in_another_network()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Value.1=vpc-1",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo/></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo><item><groupId>sg-in-another-network</groupId><vpcId>vpc-2</vpcId></item></securityGroupInfo></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSecurityGroup&",
        200,
        "<CreateSecurityGroupResponse><groupId>sg-1</groupId></CreateSecurityGroupResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=AuthorizeSecurityGroupIngress&",
        200,
        "<AuthorizeSecurityGroupIngressResponse><return>true</return></AuthorizeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let creations = server.requests_received_with_body_containing("Action=CreateSecurityGroup&");
    let form = decode_form(&creations.first().ok_or("no creation request")?.body);
    assert_eq!(
        form,
        [
            "Action=CreateSecurityGroup",
            "GroupDescription=BYOC VPN server",
            "GroupName=byocvpn-security-group",
            "TagSpecification.1.ResourceType=security-group",
            "TagSpecification.1.Tag.1.Key=created-by",
            "TagSpecification.1.Tag.1.Value=byocvpn",
            "Version=2016-11-15",
            "VpcId=vpc-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn adds_the_missing_rules_when_the_security_group_lost_some()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo><item><groupId>sg-1</groupId><ipPermissions><item><ipProtocol>udp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item></ipPermissions></item></securityGroupInfo></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=AuthorizeSecurityGroupIngress&",
        200,
        "<AuthorizeSecurityGroupIngressResponse><return>true</return></AuthorizeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests =
        server.requests_received_with_body_containing("Action=AuthorizeSecurityGroupIngress&");
    let rules = read_ingress_rules(&requests.first().ok_or("no rule request")?.body);
    assert_eq!(
        rules,
        ["tcp 51820-51820 0.0.0.0/0", "tcp 51820-51820 ::/0",]
    );
    Ok(())
}

#[tokio::test]
async fn removes_a_rule_that_opens_another_port() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo><item><groupId>sg-1</groupId><ipPermissions><item><ipProtocol>udp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item><item><ipProtocol>tcp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item><item><ipProtocol>tcp</ipProtocol><fromPort>22</fromPort><toPort>22</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges></item></ipPermissions></item></securityGroupInfo></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RevokeSecurityGroupIngress&",
        200,
        "<RevokeSecurityGroupIngressResponse><return>true</return></RevokeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests =
        server.requests_received_with_body_containing("Action=RevokeSecurityGroupIngress&");
    let rules = read_ingress_rules(&requests.first().ok_or("no removal request")?.body);
    assert_eq!(rules, ["tcp 22-22 0.0.0.0/0",]);
    Ok(())
}

#[tokio::test]
async fn adds_no_rule_when_it_only_removes_an_extra_one() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSecurityGroups&",
        200,
        "<DescribeSecurityGroupsResponse><securityGroupInfo><item><groupId>sg-1</groupId><ipPermissions><item><ipProtocol>udp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item><item><ipProtocol>tcp</ipProtocol><fromPort>51820</fromPort><toPort>51820</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges><ipv6Ranges><item><cidrIpv6>::/0</cidrIpv6></item></ipv6Ranges></item><item><ipProtocol>tcp</ipProtocol><fromPort>22</fromPort><toPort>22</toPort><ipRanges><item><cidrIp>0.0.0.0/0</cidrIp></item></ipRanges></item></ipPermissions></item></securityGroupInfo></DescribeSecurityGroupsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RevokeSecurityGroupIngress&",
        200,
        "<RevokeSecurityGroupIngressResponse><return>true</return></RevokeSecurityGroupIngressResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        read_changing_actions(&server),
        ["RevokeSecurityGroupIngress"]
    );
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_that_belongs_to_the_spawn_job() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("launch", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "aws has no job step with id launch");
    Ok(())
}

#[tokio::test]
async fn rejects_a_step_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_enable_region_step("reticulate_splines", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "aws has no job step with id reticulate_splines");
    Ok(())
}

#[tokio::test]
async fn rejects_every_account_provisioning_step() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_provision_account_step("setup_vpc")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "aws has no job step with id setup_vpc");
    Ok(())
}

#[tokio::test]
async fn changes_nothing_when_the_spawn_job_verifies_a_network_that_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    let provider = build_provider(&server);

    // When
    provider
        .run_spawn_step("setup_network", "eu-west-3")
        .await?;

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn repairs_the_region_when_the_spawn_job_finds_its_subnet_missing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_internet_gateway(&server, "eu-west-3");
    script_existing_security_group(&server, "eu-west-3");
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeAvailabilityZones&",
        200,
        "<DescribeAvailabilityZonesResponse><availabilityZoneInfo><item><zoneName>eu-west-3a</zoneName></item><item><zoneName>eu-west-3b</zoneName></item></availabilityZoneInfo></DescribeAvailabilityZonesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=CreateSubnet&",
        200,
        "<CreateSubnetResponse><subnet><subnetId>subnet-1</subnetId></subnet></CreateSubnetResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=ModifySubnetAttribute&",
        200,
        "<ModifySubnetAttributeResponse><return>true</return></ModifySubnetAttributeResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .run_spawn_step("setup_network", "eu-west-3")
        .await?;

    // Then
    assert_eq!(
        read_changing_actions(&server),
        [
            "CreateSubnet",
            "ModifySubnetAttribute",
            "ModifySubnetAttribute"
        ]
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
    provider.run_spawn_step("launch", "eu-west-3").await?;
    provider
        .run_spawn_step("wireguard_ready", "eu-west-3")
        .await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}

#[tokio::test]
async fn rejects_an_enable_region_step_run_as_a_spawn_step() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let message = provider
        .run_spawn_step("setup_vpc", "eu-west-3")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "aws has no job step with id setup_vpc");
    Ok(())
}
