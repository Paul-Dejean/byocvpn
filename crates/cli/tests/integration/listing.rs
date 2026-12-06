use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, write_aws_credentials};

#[tokio::test]
async fn reports_no_active_instances_when_the_cloud_has_no_server()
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
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " INFO no active instances\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn prints_the_provider_id_region_address_and_state_of_each_server()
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

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " INFO aws  i-0123456789abcdef0  eu-west-3  203.0.113.10  Running\n"
                .to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn prints_a_stopped_server_as_stopped() -> StdResult<(), Box<dyn StdError>> {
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>stopped</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " INFO aws  i-0123456789abcdef0  eu-west-3  203.0.113.10  Stopped\n"
                .to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_that_is_terminated() -> StdResult<(), Box<dyn StdError>> {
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
        "<DescribeInstancesResponse><reservationSet><item><instancesSet><item><instanceId>i-0123456789abcdef0</instanceId><instanceState><name>terminated</name></instanceState><instanceType>t3.micro</instanceType><launchTime>2026-01-01T00:00:00.000Z</launchTime><ipAddress>203.0.113.10</ipAddress><ipv6Address>2a05:d012:abc:de00::10</ipv6Address><tagSet><item><key>created-by</key><value>byocvpn</value></item></tagSet></item></instancesSet></item></reservationSet></DescribeInstancesResponse>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " INFO no active instances\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn asks_only_the_given_region_when_a_region_is_given() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=DescribeInstances&",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );

    // When
    run_cli(
        directory.path(),
        &server,
        &["list", "--region", "eu-west-3"],
    )
    .await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/ec2.eu-west-3/"]
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_credentials_when_none_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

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

#[tokio::test]
async fn warns_and_reports_no_active_instances_when_the_cloud_cannot_be_listed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        403,
        "<Response><Errors><Error><Code>UnauthorizedOperation</Code><Message>You are not authorized to perform this operation.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " WARN could not list servers provider=aws error=ec2:DescribeRegions rejected with UnauthorizedOperation: You are not authorized to perform this operation.\n INFO no active instances\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn rejects_a_provider_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(directory.path(), &server, &["list", "--provider", "nimbus"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "error: invalid value 'nimbus' for '--provider <PROVIDER>': Matching variant not found\n\nFor more information, try '--help'.\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_saved_credentials_file_cannot_be_parsed() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write(directory.path().join("credentials"), "[AWS\naccess_key_id")?;

    // When
    let outcome = run_cli(directory.path(), &server, &["list"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR invalid credentials file format: 2:14 expecting \"[Some(']')]\" but found EOF.\n".to_string(),
        }
    );
    Ok(())
}
