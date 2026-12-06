use std::{
    env::var_os,
    error::Error as StdError,
    io::{Error as IoError, Write},
    process::{Command, Stdio, id as read_process_id},
    result::Result as StdResult,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

use tokio::{
    io::AsyncReadExt,
    net::TcpStream,
    time::{Instant, sleep, timeout},
};

const CONTAINER_TESTS_VARIABLE: &str = "BYOCVPN_CONTAINER_TESTS";
const CONTAINER_TESTS_REFUSAL: &str = "refusing to start a container: these tests build images and run privileged Docker containers, set BYOCVPN_CONTAINER_TESTS=1 to run them";
const FIXTURES_DIRECTORY: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/server_startup");
const SCRIPT_PATH_IN_CONTAINER: &str = "/root/startup.sh";
const SETUP_LOG_PATH_IN_CONTAINER: &str = "/var/log/byocvpn-setup.log";
const STATUS_PORT_IN_CONTAINER: &str = "51820/tcp";
const PENDING_STATUS: &str = r#"{"status":"pending"}"#;
const BOOT_TIMEOUT: Duration = Duration::from_secs(60);
const SETUP_TIMEOUT: Duration = Duration::from_secs(600);
const STATUS_ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(500);

static STARTED_CONTAINERS: AtomicU32 = AtomicU32::new(0);

type ContainerResult<T> = StdResult<T, Box<dyn StdError>>;

#[derive(Debug, Clone, Copy)]
pub enum ServerImage {
    Ubuntu2204,
    AmazonLinux2023,
}

impl ServerImage {
    const fn name(self) -> &'static str {
        match self {
            Self::Ubuntu2204 => "ubuntu-22.04",
            Self::AmazonLinux2023 => "amazonlinux-2023",
        }
    }
}

pub struct ServerContainer {
    name: String,
}

impl ServerContainer {
    pub async fn start(image: ServerImage) -> ContainerResult<Self> {
        if var_os(CONTAINER_TESTS_VARIABLE).is_none_or(|value| value != "1") {
            return Err(CONTAINER_TESTS_REFUSAL.into());
        }

        let image_tag = format!("byocvpn-server-startup-test:{}", image.name());
        let image_directory = format!("{FIXTURES_DIRECTORY}/{}", image.name());
        run_docker(&["build", "--quiet", "--tag", &image_tag, &image_directory])?;

        let name = format!(
            "byocvpn-server-startup-{}-{}",
            read_process_id(),
            STARTED_CONTAINERS.fetch_add(1, Ordering::Relaxed)
        );
        run_docker(&[
            "run",
            "--detach",
            "--name",
            &name,
            "--privileged",
            "--sysctl",
            "net.ipv6.conf.all.disable_ipv6=0",
            "--publish",
            "127.0.0.1::51820/tcp",
            &image_tag,
        ])?;
        let container = Self { name };
        container.wait_until_booted().await?;
        Ok(container)
    }

    pub async fn run_until_setup_ends(&self, startup_script: &str) -> ContainerResult<()> {
        self.write_file(SCRIPT_PATH_IN_CONTAINER, startup_script)?;
        run_docker(&[
            "exec",
            "--detach",
            &self.name,
            "bash",
            SCRIPT_PATH_IN_CONTAINER,
        ])?;

        let deadline = Instant::now() + SETUP_TIMEOUT;
        while Instant::now() < deadline {
            if self
                .read_status()
                .await
                .is_ok_and(|status| !status.is_empty() && status != PENDING_STATUS)
            {
                return Ok(());
            }
            sleep(POLL_INTERVAL).await;
        }
        Err(format!(
            "the setup did not end within {SETUP_TIMEOUT:?}, the setup log ends with:\n{}",
            self.read_end_of_setup_log()
        )
        .into())
    }

    pub async fn read_status(&self) -> ContainerResult<String> {
        let published_address = run_docker(&["port", &self.name, STATUS_PORT_IN_CONTAINER])?;
        let host_port = published_address
            .lines()
            .next()
            .and_then(|address| address.rsplit(':').next())
            .ok_or("the status port is not published")?;

        let mut answer = String::new();
        let mut connection = TcpStream::connect(format!("127.0.0.1:{host_port}")).await?;
        timeout(
            STATUS_ANSWER_TIMEOUT,
            connection.read_to_string(&mut answer),
        )
        .await??;
        Ok(answer.trim().to_string())
    }

    pub fn read_wireguard_peers(&self) -> ContainerResult<Vec<String>> {
        let peers = run_docker(&["exec", &self.name, "wg", "show", "wg0", "peers"])?;
        Ok(peers.lines().map(str::to_string).collect())
    }

    pub fn read_wireguard_listen_port(&self) -> ContainerResult<String> {
        let listen_port = run_docker(&["exec", &self.name, "wg", "show", "wg0", "listen-port"])?;
        Ok(listen_port.trim().to_string())
    }

    async fn wait_until_booted(&self) -> ContainerResult<()> {
        let deadline = Instant::now() + BOOT_TIMEOUT;
        while Instant::now() < deadline {
            let system_state = Command::new("docker")
                .args(["exec", &self.name, "systemctl", "is-system-running"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()?;
            let system_state = String::from_utf8_lossy(&system_state.stdout);
            if matches!(system_state.trim(), "running" | "degraded") {
                return Ok(());
            }
            sleep(POLL_INTERVAL).await;
        }
        Err(format!("systemd did not finish booting within {BOOT_TIMEOUT:?}").into())
    }

    fn write_file(&self, path_in_container: &str, contents: &str) -> ContainerResult<()> {
        let mut writer = Command::new("docker")
            .args([
                "exec",
                "--interactive",
                &self.name,
                "tee",
                path_in_container,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut writer_input = writer
            .stdin
            .take()
            .ok_or("the input of docker exec is not available")?;
        writer_input.write_all(contents.as_bytes())?;
        drop(writer_input);
        let status = writer.wait()?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("writing {path_in_container} in the container exited with {status}").into())
        }
    }

    fn read_end_of_setup_log(&self) -> String {
        run_docker(&[
            "exec",
            &self.name,
            "tail",
            "-n",
            "30",
            SETUP_LOG_PATH_IN_CONTAINER,
        ])
        .unwrap_or_else(|error| format!("(the setup log could not be read: {error})"))
    }
}

impl Drop for ServerContainer {
    fn drop(&mut self) {
        drop(
            Command::new("docker")
                .args(["rm", "--force", "--volumes", &self.name])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status(),
        );
    }
}

fn run_docker(arguments: &[&str]) -> ContainerResult<String> {
    let output = Command::new("docker")
        .args(arguments)
        .stdin(Stdio::null())
        .output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Box::new(IoError::other(format!(
            "docker {} exited with {}: {}",
            arguments.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))))
    }
}
