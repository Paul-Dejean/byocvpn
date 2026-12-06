use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{
    CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{build_provider, decode_form};

#[tokio::test]
async fn lists_the_server_with_its_public_addresses_when_a_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_every_server_tagged_by_the_app_whatever_its_state()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.list_instances(Some("eu-west-3")).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=DescribeInstances&");
    let form = decode_form(&requests.first().ok_or("no listing request")?.body);
    assert_eq!(
        form,
        [
            "Action=DescribeInstances",
            "Filter.1.Name=tag:created-by",
            "Filter.1.Value.1=byocvpn",
            "Version=2016-11-15",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_spot_server_as_spot() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><instanceLifecycle>spot</instanceLifecycle><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::Spot,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_server_without_name_or_spawn_id_when_it_only_has_the_tag_of_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: None,
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: None,
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_stopped_when_the_cloud_reports_it_stopped()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>stopped</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Stopped]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_stopping()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>stopping</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Stopping]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminating_when_the_cloud_reports_it_shutting_down()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>shutting-down</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminating]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminated_when_the_cloud_reports_it_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>terminated</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminated]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_pending()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>pending</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Spawning]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_with_an_empty_ipv4_address_when_it_has_no_public_ipv4_address()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: String::new(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_with_an_empty_ipv6_address_when_it_has_no_public_ipv6_address()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: String::new(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_no_server_when_the_region_has_none() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn lists_the_servers_of_every_region_when_no_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>us-east-1</regionName></item><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_servers_of_the_other_regions_when_one_region_cannot_be_listed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>us-east-1</regionName></item><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeInstances&",
        401,
        "<Response><Errors><Error><Code>AuthFailure</Code><Message>This region is not enabled</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_given_region_cannot_be_listed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        401,
        "<Response><Errors><Error><Code>AuthFailure</Code><Message>This region is not enabled</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .list_instances(Some("eu-west-3"))
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:DescribeInstances rejected with AuthFailure: This region is not enabled"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_regions_cannot_be_listed_and_no_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        403,
        "<Response><Errors><Error><Code>UnauthorizedOperation</Code><Message>You are not authorized to perform this operation.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .list_instances(None)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:DescribeRegions rejected with UnauthorizedOperation: You are not authorized to perform this operation."
    );
    Ok(())
}
