use std::{error::Error as StdError, result::Result as StdResult};

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use byocvpn_core::{
    cloud_provider::{
        CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
        SpawnInstanceParams,
    },
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{
    build_provider, build_spawn_params, decode_form, read_changing_actions, script_boot_image,
    script_existing_network, select_fields,
};

#[tokio::test]
async fn returns_the_running_server_with_its_public_addresses() -> StdResult<(), Box<dyn StdError>>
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instance = provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    assert_eq!(
        InstanceInfo {
            launched_at: None,
            ..instance
        },
        InstanceInfo {
            id: "i-0123456789abcdef0".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-west-3".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2a05:d012:abc:de00::10".to_string(),
            provider: CloudProviderName::Aws,
            instance_type: "t3.micro".to_string(),
            launched_at: None,
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }
    );
    Ok(())
}

#[tokio::test]
async fn returns_a_spot_server_when_spot_capacity_is_asked_for() -> StdResult<(), Box<dyn StdError>>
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let instance = provider
        .spawn_instance(&SpawnInstanceParams {
            capacity_mode: CapacityMode::Spot,
            ..build_spawn_params()
        })
        .await?;

    // Then
    assert_eq!(instance.capacity_mode, CapacityMode::Spot);
    Ok(())
}

#[tokio::test]
async fn launches_one_small_server_from_the_amazon_linux_image_of_the_region()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    assert_eq!(
        select_fields(&form, &["ImageId", "InstanceType", "MinCount", "MaxCount"]),
        [
            "ImageId=ami-0123456789abcdef0",
            "InstanceType=t3.micro",
            "MaxCount=1",
            "MinCount=1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn launches_the_server_in_the_subnet_and_security_group_of_the_app()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    assert_eq!(
        select_fields(&form, &["SubnetId", "SecurityGroupId."]),
        ["SecurityGroupId.1=sg-1", "SubnetId=subnet-1",]
    );
    Ok(())
}

#[tokio::test]
async fn tags_the_server_with_its_name_the_app_and_the_spawn_id() -> StdResult<(), Box<dyn StdError>>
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    assert_eq!(
        select_fields(&form, &["TagSpecification."]),
        [
            "TagSpecification.1.ResourceType=instance",
            "TagSpecification.1.Tag.1.Key=Name",
            "TagSpecification.1.Tag.1.Value=byocvpn-server",
            "TagSpecification.1.Tag.2.Key=created-by",
            "TagSpecification.1.Tag.2.Value=byocvpn",
            "TagSpecification.1.Tag.3.Key=byocvpn-spawn-id",
            "TagSpecification.1.Tag.3.Value=spawn-1",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_no_market_options_when_the_server_is_on_demand()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    assert_eq!(
        select_fields(&form, &["InstanceMarketOptions."]),
        Vec::<String>::new()
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_a_one_time_spot_server_terminated_on_interruption_when_the_server_is_spot()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .spawn_instance(&SpawnInstanceParams {
            capacity_mode: CapacityMode::Spot,
            ..build_spawn_params()
        })
        .await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    assert_eq!(
        select_fields(&form, &["InstanceMarketOptions."]),
        [
            "InstanceMarketOptions.MarketType=spot",
            "InstanceMarketOptions.SpotOptions.InstanceInterruptionBehavior=terminate",
            "InstanceMarketOptions.SpotOptions.SpotInstanceType=one-time",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_private_key_of_the_server()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    let user_data = select_fields(&form, &["UserData"]);
    let encoded_script = user_data
        .first()
        .and_then(|field| field.strip_prefix("UserData="))
        .ok_or("no startup script")?;
    let script = String::from_utf8(BASE64.decode(encoded_script)?)?;
    assert!(script.contains("server-private-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn passes_a_startup_script_holding_the_public_key_of_the_client()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.spawn_instance(&build_spawn_params()).await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=RunInstances&");
    let form = decode_form(&requests.first().ok_or("no launch request")?.body);
    let user_data = select_fields(&form, &["UserData"]);
    let encoded_script = user_data
        .first()
        .and_then(|field| field.strip_prefix("UserData="))
        .ok_or("no startup script")?;
    let script = String::from_utf8(BASE64.decode(encoded_script)?)?;
    assert!(script.contains("client-public-key"), "{script}");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_region_has_no_amazon_linux_image() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    server.respond(
        "POST /ssm.eu-west-3/",
        400,
        r#"{"__type":"ParameterNotFound","message":"Parameter not found"}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "AMI al2023 not found");
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_not_found_when_the_region_has_no_amazon_linux_image()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    server.respond(
        "POST /ssm.eu-west-3/",
        400,
        r#"{"__type":"ParameterNotFound","message":"Parameter not found"}"#,
    );
    let provider = build_provider(&server);

    // When
    let kind = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::NotFound));
    Ok(())
}

#[tokio::test]
async fn launches_nothing_when_the_region_has_no_amazon_linux_image()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    server.respond(
        "POST /ssm.eu-west-3/",
        400,
        r#"{"__type":"ParameterNotFound","message":"Parameter not found"}"#,
    );
    let provider = build_provider(&server);

    // When
    drop(provider.spawn_instance(&build_spawn_params()).await);

    // Then
    assert_eq!(read_changing_actions(&server), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_image_lookup_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    server.respond(
        "POST /ssm.eu-west-3/",
        400,
        r#"{"__type":"AccessDeniedException","message":"User is not authorized to perform ssm:GetParameter"}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ssm:GetParameter rejected with AccessDeniedException: User is not authorized to perform ssm:GetParameter"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_image_parameter_has_no_value() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    server.respond("POST /ssm.eu-west-3/", 200, r#"{"Parameter":{}}"#);
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "AMI parameter is missing value");
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_launch_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    script_boot_image(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RunInstances&",
        400,
        "<Response><Errors><Error><Code>InstanceLimitExceeded</Code><Message>You have requested more instances than your current limit allows.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:RunInstances rejected with InstanceLimitExceeded: You have requested more instances than your current limit allows."
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_a_quota_problem_when_the_spot_limit_is_reached()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    script_boot_image(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RunInstances&",
        400,
        "<Response><Errors><Error><Code>MaxSpotInstanceCountExceeded</Code><Message>Max spot instance count exceeded</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider
        .spawn_instance(&SpawnInstanceParams {
            capacity_mode: CapacityMode::Spot,
            ..build_spawn_params()
        })
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn fails_when_the_launch_answer_names_no_server() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network(&server, "eu-west-3");
    script_boot_image(&server, "eu-west-3");
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=RunInstances&",
        200,
        "<RunInstancesResponse><instancesSet/></RunInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "instance is missing instanceId");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_server_is_terminated_while_it_starts() -> StdResult<(), Box<dyn StdError>> {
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>terminated</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "instance did not reach the running state");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_running_server_has_no_public_ipv4_address()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "instance i-0123456789abcdef0 has no public IPv4 address"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_running_server_has_no_public_ipv6_address()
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><tagSet><item><key>Name</key><value>byocvpn-server</value></item><item><key>created-by</key><value>byocvpn</value></item><item><key>byocvpn-spawn-id</key><value>spawn-1</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .spawn_instance(&build_spawn_params())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "instance i-0123456789abcdef0 has no public IPv6 address"
    );
    Ok(())
}
