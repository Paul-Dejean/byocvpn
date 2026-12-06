use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, write_aws_credentials};

#[tokio::test]
async fn succeeds_when_the_server_with_the_given_id_is_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0123456789abcdef0"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn asks_the_cloud_to_terminate_the_server_with_the_given_id()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );

    // When
    run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0123456789abcdef0"],
    )
    .await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=TerminateInstances&")
            .iter()
            .map(|request| request.body.as_str())
            .collect::<Vec<&str>>(),
        ["Action=TerminateInstances&Version=2016-11-15&InstanceId.1=i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_no_server_has_the_given_id() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0000000000000000f"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR instance i-0000000000000000f was not found\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn terminates_nothing_when_no_server_has_the_given_id() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );

    // When
    run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0000000000000000f"],
    )
    .await?;

    // Then
    assert_eq!(
        server.requests_received_with_body_containing("Action=TerminateInstances&"),
        []
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_reason_of_the_cloud_when_the_cloud_refuses()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        403,
        "<Response><Errors><Error><Code>UnauthorizedOperation</Code><Message>You are not authorized to perform this operation.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0123456789abcdef0"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR ec2:TerminateInstances rejected with UnauthorizedOperation: You are not authorized to perform this operation.\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_no_id_is_given_and_there_is_no_server() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["terminate"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR No servers found\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_instead_of_asking_when_no_id_is_given_and_nobody_can_answer()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["terminate"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR Prompt failed: IO error: not a terminal\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn terminates_nothing_when_no_id_is_given_and_nobody_can_answer()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>running</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );

    // When
    run_cli(directory.path(), &server, &["terminate"]).await?;

    // Then
    assert_eq!(
        server.requests_received_with_body_containing("Action=TerminateInstances&"),
        []
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_credentials_when_none_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["terminate", "i-0123456789abcdef0"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR no cloud provider credentials found; add your credentials in the desktop app first\n".to_string(),
        }
    );
    Ok(())
}
