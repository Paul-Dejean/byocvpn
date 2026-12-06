use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, run_cli_in_namespace, write_aws_credentials};

#[tokio::test]
async fn asks_for_the_servers_created_by_byocvpn_when_no_namespace_is_set()
-> StdResult<(), Box<dyn StdError>> {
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
            .map(|request| request.body.as_str())
            .collect::<Vec<&str>>(),
        [
            "Action=DescribeInstances&Version=2016-11-15&Filter.1.Name=tag%3Acreated-by&Filter.1.Value.1=byocvpn"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn asks_only_for_the_servers_of_the_namespace_when_one_is_set()
-> StdResult<(), Box<dyn StdError>> {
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
    run_cli_in_namespace(
        directory.path(),
        &server,
        "byocvpn-e2e",
        &["list", "--region", "eu-west-3"],
    )
    .await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .map(|request| request.body.as_str())
            .collect::<Vec<&str>>(),
        [
            "Action=DescribeInstances&Version=2016-11-15&Filter.1.Name=tag%3Acreated-by&Filter.1.Value.1=byocvpn-e2e"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn refuses_to_run_when_the_namespace_is_not_a_valid_name() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;

    // When
    let outcome = run_cli_in_namespace(
        directory.path(),
        &server,
        "My Namespace",
        &["list", "--region", "eu-west-3"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR invalid value for namespace: it must start with a lowercase letter\n"
                .to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_nothing_when_the_namespace_is_not_a_valid_name()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;

    // When
    run_cli_in_namespace(
        directory.path(),
        &server,
        "My Namespace",
        &["list", "--region", "eu-west-3"],
    )
    .await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}
