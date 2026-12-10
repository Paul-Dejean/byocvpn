#[cfg(windows)]
mod service;

use std::env::args;
#[cfg(windows)]
use std::process::ExitCode;

#[cfg(not(windows))]
use byocvpn_core::{
    error::Result,
    logging::{LoggingFormat, initialize_logging},
};
use byocvpn_daemon::{
    daemon::run_daemon,
    firewall::{Firewall, build_system_firewall},
    vpn::restore::recover_interrupted_dns_override,
};
#[cfg(windows)]
use tokio::runtime::Builder as RuntimeBuilder;

const RESTORE_DNS_ARGUMENT: &str = "restore-dns";
const REMOVE_KILL_SWITCH_ARGUMENT: &str = "remove-kill-switch";

#[cfg(not(windows))]
#[tokio::main]
async fn main() -> Result<()> {
    if args().nth(1).as_deref() == Some(RESTORE_DNS_ARGUMENT) {
        initialize_logging("info", LoggingFormat::DETAILED);
        recover_interrupted_dns_override();
        return Ok(());
    }
    if args().nth(1).as_deref() == Some(REMOVE_KILL_SWITCH_ARGUMENT) {
        initialize_logging("info", LoggingFormat::DETAILED);
        return build_system_firewall().remove_rules();
    }
    run_daemon().await
}

#[cfg(windows)]
fn main() -> ExitCode {
    if args().nth(1).as_deref() == Some(RESTORE_DNS_ARGUMENT) {
        recover_interrupted_dns_override();
        return ExitCode::SUCCESS;
    }
    if args().nth(1).as_deref() == Some(REMOVE_KILL_SWITCH_ARGUMENT) {
        return remove_kill_switch();
    }
    if service::start_as_service().is_ok() {
        return ExitCode::SUCCESS;
    }
    run_daemon_in_foreground()
}

#[cfg(windows)]
#[expect(
    clippy::print_stderr,
    reason = "the logger is only initialized once the daemon runs, so the failure can only reach stderr"
)]
fn remove_kill_switch() -> ExitCode {
    match build_system_firewall().remove_rules() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Failed to remove the kill switch: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
#[expect(
    clippy::print_stderr,
    reason = "the logger is only initialized once the daemon runs, so startup failures can only reach stderr"
)]
fn run_daemon_in_foreground() -> ExitCode {
    let runtime = match RuntimeBuilder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("Failed to build tokio runtime: {error}");
            return ExitCode::FAILURE;
        }
    };

    runtime.block_on(async {
        match run_daemon().await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Daemon error: {error}");
                ExitCode::FAILURE
            }
        }
    })
}
