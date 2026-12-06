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
    firewall::{Firewall, system_firewall},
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
        return system_firewall().remove_rules();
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
    if windows_service_impl::start_as_service().is_ok() {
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
    match system_firewall().remove_rules() {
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

#[cfg(windows)]
mod windows_service_impl {
    use std::{
        ffi::OsString,
        sync::mpsc::{self, Receiver, Sender},
        time::Duration,
    };

    use byocvpn_daemon::{
        daemon::run_daemon,
        firewall::{Firewall, system_firewall},
        vpn::restore::recover_interrupted_dns_override,
    };
    use tokio::{runtime::Builder as RuntimeBuilder, task::spawn_blocking};
    use tracing::{debug, error, info, warn};
    use windows_service::{
        Result as ServiceResult, define_windows_service,
        service::{
            ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
            ServiceType,
        },
        service_control_handler::{self, ServiceControlHandlerResult, ServiceStatusHandle},
        service_dispatcher,
    };

    define_windows_service!(ffi_service_main, service_main);

    pub fn start_as_service() -> ServiceResult<()> {
        service_dispatcher::start(get_service_name(), ffi_service_main)
    }

    const fn get_service_name() -> &'static str {
        if cfg!(debug_assertions) {
            "byocvpn-daemon-dev"
        } else {
            "byocvpn-daemon"
        }
    }

    fn service_main(_arguments: Vec<OsString>) {
        let (shutdown_sender, shutdown_receiver) = mpsc::channel::<()>();
        let Some(status_handle) = register_control_handler(shutdown_sender) else {
            return;
        };

        if let Err(error) = status_handle.set_service_status(build_service_status(
            ServiceState::Running,
            ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        )) {
            error!(%error, "failed to set service status to Running");
            return;
        }

        run_daemon_until_stopped(shutdown_receiver);

        if let Err(error) = status_handle.set_service_status(build_service_status(
            ServiceState::Stopped,
            ServiceControlAccept::empty(),
        )) {
            warn!(%error, "failed to set service status to Stopped");
        }
    }

    fn register_control_handler(shutdown_sender: Sender<()>) -> Option<ServiceStatusHandle> {
        let registration =
            service_control_handler::register(get_service_name(), move |control_event| {
                match control_event {
                    ServiceControl::Stop | ServiceControl::Shutdown => {
                        if shutdown_sender.send(()).is_err() {
                            debug!("service stop requested after the daemon already stopped");
                        }
                        ServiceControlHandlerResult::NoError
                    }
                    ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
                    _ => ServiceControlHandlerResult::NotImplemented,
                }
            });
        match registration {
            Ok(status_handle) => Some(status_handle),
            Err(error) => {
                error!(%error, "failed to register service control handler");
                None
            }
        }
    }

    fn run_daemon_until_stopped(shutdown_receiver: Receiver<()>) {
        let runtime = match RuntimeBuilder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => {
                error!(%error, "failed to build tokio runtime");
                return;
            }
        };

        runtime.block_on(async {
            tokio::select! {
                result = run_daemon() => {
                    if let Err(error) = result {
                        error!(%error, "daemon exited with error");
                    }
                }
                _ = spawn_blocking(move || shutdown_receiver.recv()) => {
                    info!("service stop signal received");
                    recover_interrupted_dns_override();
                    if let Err(error) = system_firewall().remove_rules() {
                        warn!(%error, "kill switch not removed on service stop");
                    }
                }
            }
        });
    }

    fn build_service_status(
        current_state: ServiceState,
        controls_accepted: ServiceControlAccept,
    ) -> ServiceStatus {
        ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state,
            controls_accepted,
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        }
    }
}
