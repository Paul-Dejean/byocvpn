use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{cloud_provider::CloudProvider, managed_resources::ResourceNamespace};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{
    build_provider, build_spawn_params, decode_form, script_boot_image, script_existing_network,
    script_existing_vpc, script_network_without_internet_gateway, script_subnet_creation,
    select_fields,
};

#[tokio::test]
async fn looks_for_the_network_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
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
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("setup_vpc", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeVpcs&");
    let form = decode_form(&requests.first().ok_or("no DescribeVpcs request")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeVpcs",
            "Filter.1.Name=tag:Name",
            "Filter.1.Value.1=byocvpn-e2e-vpc",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_network_after_the_namespace_when_it_creates_it()
-> StdResult<(), Box<dyn StdError>> {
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
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("setup_vpc", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateVpc&");
    let form = decode_form(&requests.first().ok_or("no CreateVpc request")?.body);
    assert_eq!(
        select_fields(&form, &["TagSpecification."]),
        [
            "TagSpecification.1.ResourceType=vpc",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-e2e-vpc",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn-e2e",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_route_table_and_the_internet_gateway_after_the_namespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_network_without_internet_gateway(&server, "eu-west-3");
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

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
                "Tag.1.Value=byocvpn-e2e-main-route-table",
                "Tag.2.Key=created-by",
                "Tag.2.Value=byocvpn-e2e",
                "Version=2016-11-15",
            ],
            vec![
                "Action=CreateTags",
                "ResourceId.1=igw-1",
                "Tag.1.Key=Name",
                "Tag.1.Value=byocvpn-e2e-igw",
                "Tag.2.Key=created-by",
                "Tag.2.Value=byocvpn-e2e",
                "Version=2016-11-15",
            ],
        ]
    );
    Ok(())
}

#[tokio::test]
async fn looks_for_the_subnet_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_vpc(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeSubnets&",
        200,
        "<DescribeSubnetsResponse><subnetSet/></DescribeSubnetsResponse>",
    );
    script_subnet_creation(&server, "eu-west-3");
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeSubnets&");
    let form = decode_form(&requests.first().ok_or("no DescribeSubnets request")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeSubnets",
            "Filter.1.Name=vpc-id",
            "Filter.1.Value.1=vpc-1",
            "Filter.2.Name=tag:Name",
            "Filter.2.Value.1=byocvpn-e2e-subnet",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_subnet_after_the_namespace_when_it_creates_it()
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
    script_subnet_creation(&server, "eu-west-3");
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_subnets", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateSubnet&");
    let form = decode_form(&requests.first().ok_or("no CreateSubnet request")?.body);
    assert_eq!(
        select_fields(&form, &["TagSpecification."]),
        [
            "TagSpecification.1.ResourceType=subnet",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-e2e-subnet",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn-e2e",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn looks_for_the_security_group_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>>
{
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
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeSecurityGroups&");
    let form = decode_form(
        &requests
            .first()
            .ok_or("no DescribeSecurityGroups request")?
            .body,
    );
    assert_eq!(
        form,
        [
            "Action=DescribeSecurityGroups",
            "Filter.1.Name=group-name",
            "Filter.1.Value.1=byocvpn-e2e-security-group",
            "Filter.2.Name=vpc-id",
            "Filter.2.Value.1=vpc-1",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_security_group_after_the_namespace_when_it_creates_it()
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
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider
        .run_enable_region_step("region_security_group", "eu-west-3")
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=CreateSecurityGroup&");
    let form = decode_form(
        &requests
            .first()
            .ok_or("no CreateSecurityGroup request")?
            .body,
    );
    assert_eq!(
        select_fields(&form, &["GroupName", "TagSpecification."]),
        [
            "GroupName=byocvpn-e2e-security-group",
            "TagSpecification.1.ResourceType=security-group",
            "TagSpecification.1.Tag.1.Key=created-by",
            "TagSpecification.1.Tag.1.Value=byocvpn-e2e",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn names_and_tags_the_server_after_the_namespace_when_it_launches_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    script_boot_image(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RunInstances&",
        200,
        "<RunInstancesResponse><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId></item></instancesSet></RunInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn-e2e</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no RunInstances request")?.body);
    assert_eq!(
        select_fields(&form, &["TagSpecification."]),
        [
            "TagSpecification.1.ResourceType=instance",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-e2e-server",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn-e2e",
            "TagSpecification.1.Tag.3.Key=byocvpn-spawn-id",
            "TagSpecification.1.Tag.3.Value=spawn-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_launched_server_named_after_the_namespace() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    script_boot_image(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RunInstances&",
        200,
        "<RunInstancesResponse><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId></item></instancesSet></RunInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn-e2e</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(instance.name, Some("byocvpn-e2e-server".to_string()));
    Ok(())
}

#[tokio::test]
async fn asks_only_for_the_servers_tagged_with_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn-e2e</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server).in_namespace(ResourceNamespace::new("byocvpn-e2e")?);

    // When
    provider.list_instances(Some("eu-west-3")).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeInstances&");
    let form = decode_form(&requests.first().ok_or("no DescribeInstances request")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeInstances",
            "Filter.1.Name=tag:created-by",
            "Filter.1.Value.1=byocvpn-e2e",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}
