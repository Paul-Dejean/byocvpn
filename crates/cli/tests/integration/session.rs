use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, write_aws_credentials};

#[tokio::test]
async fn reports_not_connected_when_the_daemon_is_not_running() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;

    // When
    let outcome = run_cli(directory.path(), &server, &["disconnect"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: " INFO not connected to any VPN\n".to_string(),
        }
    );
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn fails_to_connect_when_no_config_was_saved_for_the_server()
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
    let outcome = run_cli(
        directory.path(),
        &server,
        &["connect", "i-0123456789abcdef0"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR failed to read the WireGuard config file: No such file or directory (os error 2)\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_to_connect_when_no_server_has_the_given_id() -> StdResult<(), Box<dyn StdError>> {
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
        &["connect", "i-0000000000000000f"],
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
async fn asks_for_credentials_when_connecting_and_none_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["connect", "i-0123456789abcdef0"],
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
