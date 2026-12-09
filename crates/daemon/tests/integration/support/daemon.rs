use std::{
    env::{temp_dir, var},
    error::Error as StdError,
    fs::{copy, create_dir_all, remove_dir_all, remove_file, write},
    io::{Error as IoError, Result as IoResult},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio, id as process_id},
    result::Result as StdResult,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};

use byocvpn_core::{
    daemon::client::{DaemonClient, DaemonCommand, IpcDaemonClient},
    error::Error,
    storage::data_directory::get_data_directory,
    tunnel::{TunnelState, VpnStatus},
};
use serde_json::{Value, from_value};
use tokio::{
    runtime::Builder as RuntimeBuilder,
    sync::{Mutex, MutexGuard},
    task::spawn_blocking,
    time::{sleep, timeout},
};

use super::commands::{read_output, run_as_root, run_ignoring_failure};
#[cfg(target_os = "macos")]
use super::macos_network::remove_added_network_service;

const DAEMON_BINARY: &str = env!("CARGO_BIN_EXE_byocvpn_daemon");
const INTEGRATION_TESTS_VARIABLE: &str = "BYOCVPN_INTEGRATION_TESTS";
const INTEGRATION_TESTS_REFUSAL: &str = "refusing to start the daemon: these tests close the firewall and change the routes and DNS of this machine, set BYOCVPN_INTEGRATION_TESTS=1 on a CI runner to run them";
const RESTORE_DNS_ARGUMENT: &str = "restore-dns";
const DAEMON_PROCESS_NAME: &str = "byocvpn_daemon";
const VENDORED_WINTUN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../vendor/wintun/wintun.dll"
);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);
const RESTORE_COMMAND_TIMEOUT: Duration = Duration::from_secs(15);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
#[cfg(target_os = "linux")]
const STATE_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const LINUX_FIREWALL_TEARDOWN: [&[&str]; 6] = [
    &["-D", "OUTPUT", "-j", "BYOCVPN_OUT"],
    &["-D", "INPUT", "-j", "BYOCVPN_IN"],
    &["-F", "BYOCVPN_OUT"],
    &["-X", "BYOCVPN_OUT"],
    &["-F", "BYOCVPN_IN"],
    &["-X", "BYOCVPN_IN"],
];

const WINDOWS_DNS_OVERRIDE_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\Dnscache\Parameters\DnsPolicyConfig\{ByocVPN-DNS-Override}";

static SINGLE_DAEMON: Mutex<()> = Mutex::const_new(());
static NEXT_HOME_NUMBER: AtomicU32 = AtomicU32::new(0);

pub struct RunningDaemon {
    process: Child,
    home_directory: PathBuf,
    dns_servers_before: Vec<(String, Vec<String>)>,
    _single_daemon: MutexGuard<'static, ()>,
}

impl RunningDaemon {
    pub async fn start() -> StdResult<Self, Box<dyn StdError>> {
        if var(INTEGRATION_TESTS_VARIABLE).as_deref() != Ok("1") {
            return Err(INTEGRATION_TESTS_REFUSAL.into());
        }
        let single_daemon = SINGLE_DAEMON.lock().await;
        let home_directory = temp_dir().join(format!(
            "byocvpn-integration-{}-{}",
            process_id(),
            NEXT_HOME_NUMBER.fetch_add(1, Ordering::SeqCst)
        ));
        create_dir_all(&home_directory)?;
        stop_stale_daemon();
        place_wintun_next_to_the_daemon();
        remove_state_left_in_the_real_home();

        let mut daemon = Self {
            process: spawn_daemon(&home_directory)?,
            home_directory,
            dns_servers_before: read_macos_dns_servers(),
            _single_daemon: single_daemon,
        };
        daemon.wait_until_listening().await?;
        Ok(daemon)
    }

    pub async fn send(&self, command: DaemonCommand) -> StdResult<Value, Box<dyn StdError>> {
        let response = timeout(
            COMMAND_TIMEOUT,
            spawn_blocking(move || send_on_a_runtime_of_its_own(command)),
        )
        .await
        .map_err(|_elapsed| "the daemon did not answer the command in time")??;
        Ok(response?)
    }

    pub async fn read_state(&self) -> StdResult<TunnelState, Box<dyn StdError>> {
        let status: VpnStatus = from_value(self.send(DaemonCommand::Status).await?)?;
        Ok(status.state)
    }

    #[cfg(target_os = "linux")]
    pub async fn read_state_once_it_leaves(
        &self,
        previous_state: TunnelState,
    ) -> StdResult<TunnelState, Box<dyn StdError>> {
        let deadline = Instant::now() + STATE_TIMEOUT;
        while Instant::now() < deadline {
            let state = self.read_state().await?;
            if state != previous_state {
                return Ok(state);
            }
            sleep(POLL_INTERVAL).await;
        }
        Ok(previous_state)
    }

    pub fn save_wireguard_config(&self, file_name: &str, content: &str) -> IoResult<()> {
        if cfg!(windows) {
            let configs_directory = get_data_directory()
                .map_err(IoError::other)?
                .join("configs");
            create_dir_all(&configs_directory)?;
            return write(configs_directory.join(file_name), content);
        }
        let staged_config = self.home_directory.join(file_name);
        write(&staged_config, content)?;
        let configs_directory = self.home_directory.join(".byocvpn").join("configs");
        run_as_root(&["mkdir", "-p", &configs_directory.to_string_lossy()])?;
        run_as_root(&[
            "cp",
            &staged_config.to_string_lossy(),
            &configs_directory.join(file_name).to_string_lossy(),
        ])
    }

    pub fn crash(&mut self) {
        stop_daemon_process(&mut self.process);
    }

    pub fn restore_dns_as_the_uninstaller_does(&self) -> IoResult<()> {
        if cfg!(windows) {
            let status = Command::new(DAEMON_BINARY)
                .arg(RESTORE_DNS_ARGUMENT)
                .stdin(Stdio::null())
                .status()?;
            return if status.success() {
                Ok(())
            } else {
                Err(IoError::other(format!(
                    "the daemon's restore-dns exited with {status}"
                )))
            };
        }
        let home = format!("HOME={}", self.home_directory.display());
        run_as_root(&["env", home.as_str(), DAEMON_BINARY, RESTORE_DNS_ARGUMENT])
    }

    pub async fn restart_after_a_crash(&mut self) -> StdResult<(), Box<dyn StdError>> {
        stop_daemon_process(&mut self.process);
        self.process = spawn_daemon(&self.home_directory)?;
        self.wait_until_listening().await
    }

    pub async fn restart_with_the_firewall_opened_by_hand(
        &mut self,
    ) -> StdResult<(), Box<dyn StdError>> {
        stop_daemon_process(&mut self.process);
        open_firewall_by_hand();
        self.process = spawn_daemon(&self.home_directory)?;
        self.wait_until_listening().await
    }

    async fn wait_until_listening(&mut self) -> StdResult<(), Box<dyn StdError>> {
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = self.process.try_wait()? {
                return Err(format!("the daemon exited during startup with {status}").into());
            }
            if spawn_blocking(is_daemon_listening).await? {
                return Ok(());
            }
            sleep(POLL_INTERVAL).await;
        }
        Err("the daemon did not start listening in time".into())
    }
}

impl Drop for RunningDaemon {
    fn drop(&mut self) {
        ask_daemon_to_restore_the_machine();
        stop_daemon_process(&mut self.process);
        open_firewall_by_hand();
        #[cfg(target_os = "macos")]
        remove_added_network_service();
        restore_dns_by_hand(&self.dns_servers_before);
        drop(remove_dir_all(&self.home_directory));
    }
}

fn spawn_daemon(home_directory: &Path) -> IoResult<Child> {
    let mut command = if cfg!(windows) {
        Command::new(DAEMON_BINARY)
    } else {
        let mut command = Command::new("sudo");
        command
            .arg("-n")
            .arg("env")
            .arg(format!("HOME={}", home_directory.display()))
            .arg("RUST_LOG=info")
            .arg(DAEMON_BINARY);
        command
    };
    command.env("RUST_LOG", "info").stdin(Stdio::null()).spawn()
}

fn place_wintun_next_to_the_daemon() {
    if !cfg!(windows) {
        return;
    }
    if let Some(daemon_directory) = Path::new(DAEMON_BINARY).parent() {
        drop(copy(VENDORED_WINTUN, daemon_directory.join("wintun.dll")));
    }
}

fn stop_stale_daemon() {
    if cfg!(unix) {
        run_ignoring_failure("sudo", &["-n", "pkill", "-KILL", "-x", DAEMON_PROCESS_NAME]);
    }
}

fn remove_state_left_in_the_real_home() {
    if !cfg!(windows) {
        return;
    }
    if let Ok(data_directory) = get_data_directory() {
        drop(remove_file(data_directory.join("lockdown.json")));
        drop(remove_file(data_directory.join("session.json")));
        drop(remove_dir_all(data_directory.join("configs")));
    }
}

fn send_on_a_runtime_of_its_own(command: DaemonCommand) -> StdResult<Value, String> {
    let runtime = RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime
        .block_on(timeout(
            COMMAND_TIMEOUT,
            IpcDaemonClient.send_command(command),
        ))
        .map_err(|_elapsed| "the daemon did not answer the command in time".to_string())?
        .map_err(|error| describe_daemon_error(&error))
}

fn describe_daemon_error(error: &Error) -> String {
    match error {
        Error::Remote(payload) => payload
            .detail
            .as_ref()
            .map_or_else(|| error.to_string(), |detail| format!("{error}: {detail}")),
        _ => error.describe(),
    }
}

fn is_daemon_listening() -> bool {
    RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .is_ok_and(|runtime| runtime.block_on(IpcDaemonClient.is_daemon_running()))
}

fn ask_daemon_to_restore_the_machine() {
    let restoration = thread::spawn(|| {
        let Ok(runtime) = RuntimeBuilder::new_current_thread().enable_all().build() else {
            return;
        };
        runtime.block_on(async {
            drop(
                timeout(
                    RESTORE_COMMAND_TIMEOUT,
                    IpcDaemonClient.send_command(DaemonCommand::Disconnect),
                )
                .await,
            );
            drop(
                timeout(
                    RESTORE_COMMAND_TIMEOUT,
                    IpcDaemonClient.send_command(DaemonCommand::SetLockdown { enabled: false }),
                )
                .await,
            );
        });
    });
    drop(restoration.join());
}

fn stop_daemon_process(process: &mut Child) {
    if cfg!(windows) {
        drop(process.kill());
    } else {
        run_ignoring_failure("sudo", &["-n", "pkill", "-KILL", "-x", DAEMON_PROCESS_NAME]);
    }
    let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
    while Instant::now() < deadline {
        if !matches!(process.try_wait(), Ok(None)) {
            return;
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn read_macos_dns_servers() -> Vec<(String, Vec<String>)> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let Ok(services) = read_output("networksetup", &["-listallnetworkservices"]) else {
        return Vec::new();
    };
    services
        .lines()
        .skip(1)
        .filter(|service| !service.starts_with('*'))
        .filter_map(|service| {
            let listing = read_output("networksetup", &["-getdnsservers", service]).ok()?;
            let servers = if listing.contains("There aren't any DNS Servers") {
                vec!["Empty".to_string()]
            } else {
                listing.lines().map(ToString::to_string).collect()
            };
            Some((service.to_string(), servers))
        })
        .collect()
}

fn restore_dns_by_hand(dns_servers_before: &[(String, Vec<String>)]) {
    if cfg!(windows) {
        run_ignoring_failure("reg", &["delete", WINDOWS_DNS_OVERRIDE_KEY, "/f"]);
    }
    for (service, servers) in dns_servers_before {
        let mut arguments = vec!["-n", "networksetup", "-setdnsservers", service.as_str()];
        arguments.extend(servers.iter().map(String::as_str));
        run_ignoring_failure("sudo", &arguments);
    }
}

fn open_firewall_by_hand() {
    if cfg!(windows) {
        run_ignoring_failure(DAEMON_BINARY, &["remove-kill-switch"]);
    }
    if cfg!(target_os = "macos") {
        run_ignoring_failure("sudo", &["-n", "pfctl", "-a", "byocvpn", "-F", "all"]);
    }
    if cfg!(target_os = "linux") {
        for firewall_command in ["iptables", "ip6tables"] {
            for teardown_step in LINUX_FIREWALL_TEARDOWN {
                let mut arguments = vec!["-n", firewall_command];
                arguments.extend_from_slice(teardown_step);
                run_ignoring_failure("sudo", &arguments);
            }
        }
    }
}
