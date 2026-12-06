use std::{
    fs::write,
    io::Result as IoResult,
    path::Path,
    process::{Command, Stdio},
};

use byocvpn_infra_test_support::ScriptedHttpServer;
use tokio::task::spawn_blocking;

#[derive(Debug, PartialEq, Eq)]
pub struct CliOutcome {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub async fn run_cli(
    data_directory: &Path,
    server: &ScriptedHttpServer,
    arguments: &[&str],
) -> IoResult<CliOutcome> {
    let mut command = build_cli_command(data_directory, server, arguments);
    command.env_remove("BYOCVPN_NAMESPACE");
    run_command(command).await
}

pub async fn run_cli_in_namespace(
    data_directory: &Path,
    server: &ScriptedHttpServer,
    namespace: &str,
    arguments: &[&str],
) -> IoResult<CliOutcome> {
    let mut command = build_cli_command(data_directory, server, arguments);
    command.env("BYOCVPN_NAMESPACE", namespace);
    run_command(command).await
}

fn build_cli_command(
    data_directory: &Path,
    server: &ScriptedHttpServer,
    arguments: &[&str],
) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_byocvpn_cli"));
    command
        .args(arguments)
        .env("BYOCVPN_TEST_DATA_DIRECTORY", data_directory)
        .env("BYOCVPN_TEST_CLOUD_URL", server.get_url())
        .env("NO_COLOR", "1")
        .env("RUST_LOG", "warn,byocvpn_cli=info")
        .env_remove("RUST_LOG_STYLE")
        .stdin(Stdio::null());
    command
}

async fn run_command(mut command: Command) -> IoResult<CliOutcome> {
    let output = spawn_blocking(move || command.output()).await??;
    Ok(CliOutcome {
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

pub fn write_aws_credentials(data_directory: &Path) -> IoResult<()> {
    write(
        data_directory.join("credentials"),
        "[AWS]\naccess_key_id=AKIAIOSFODNN7EXAMPLE\nsecret_access_key=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n",
    )
}
