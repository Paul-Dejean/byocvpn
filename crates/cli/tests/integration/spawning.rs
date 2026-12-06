use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, write_aws_credentials};

#[tokio::test]
async fn asks_for_credentials_when_none_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["spawn", "--region", "eu-west-3"],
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

#[tokio::test]
async fn fails_naming_the_missing_credential_when_the_given_provider_has_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;

    // When
    let outcome = run_cli(
        directory.path(),
        &server,
        &["spawn", "--provider", "azure", "--region", "westeurope"],
    )
    .await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "ERROR missing required credential: subscription_id\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn fails_instead_of_asking_when_no_region_is_given_and_nobody_can_answer()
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

    // When
    let outcome = run_cli(directory.path(), &server, &["spawn"]).await?;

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
