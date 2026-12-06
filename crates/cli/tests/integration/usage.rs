use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{CliOutcome, run_cli, write_aws_credentials};

#[cfg(unix)]
#[tokio::test]
async fn prints_the_commands_when_help_is_asked() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(directory.path(), &server, &["--help"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(0),
            stdout: "BYOC VPN CLI\n\nUsage: byocvpn_cli <COMMAND>\n\nCommands:\n  spawn       Spawn a new server without connecting to it\n  terminate   \n  list        \n  connect     Connect to a server, choosing from your instances or spawning a new one if no ID is given\n  disconnect  Disconnect from the server you are currently connected to\n  lockdown    Block all traffic outside the VPN, even when disconnected\n  help        Print this message or the help of the given subcommand(s)\n\nOptions:\n  -h, --help  Print help\n".to_string(),
            stderr: String::new(),
        }
    );
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn rejects_a_command_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(directory.path(), &server, &["bogus"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "error: unrecognized subcommand 'bogus'\n\nUsage: byocvpn_cli <COMMAND>\n\nFor more information, try '--help'.\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn rejects_a_lockdown_action_it_does_not_know() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;

    // When
    let outcome = run_cli(directory.path(), &server, &["lockdown", "maybe"]).await?;

    // Then
    assert_eq!(
        outcome,
        CliOutcome {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "error: invalid value 'maybe' for '<ACTION>'\n  [possible values: on, off, status]\n\nFor more information, try '--help'.\n".to_string(),
        }
    );
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_nothing_when_help_is_asked() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    write_aws_credentials(directory.path())?;

    // When
    run_cli(directory.path(), &server, &["--help"]).await?;

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}
