#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Error as IoError, ErrorKind, Result as IoResult},
    net::IpAddr,
    process::ExitStatus,
    sync::{Mutex, PoisonError},
};

use async_trait::async_trait;
use byocvpn_core::error::{Result, TunnelError};
use ipnet::IpNet;
use tokio::io::DuplexStream;

use super::{
    command::{CommandOutput, CommandRunner},
    files::FileSystem,
};
use crate::{
    firewall::{Firewall, FirewallPolicy, TunnelPassage},
    relay::{RelayTarget, UpstreamDialer},
    routing::route_table::{RouteEntry, RouteTable},
};

#[derive(Debug, Default)]
pub struct InMemoryFileSystem {
    files: Mutex<BTreeMap<String, String>>,
    private_paths: Mutex<BTreeSet<String>>,
    is_read_only: bool,
}

#[derive(Debug, Default)]
pub struct ScriptedCommandRunner {
    scripted_outputs: Mutex<BTreeMap<String, CommandOutput>>,
    commands_run: Mutex<Vec<String>>,
}

#[derive(Debug, Default)]
pub struct InMemoryRouteTable {
    default_gateway: Option<IpAddr>,
    rejected_destination: Option<IpNet>,
    routes: Mutex<Vec<RouteEntry>>,
}

#[derive(Debug, Default)]
pub struct InMemoryFirewall {
    policy: Mutex<Option<FirewallPolicy>>,
    rejection: Mutex<Option<String>>,
}

#[derive(Debug, Default)]
pub struct InMemoryDialer {
    upstream: Mutex<Option<DuplexStream>>,
    dialed_targets: Mutex<Vec<RelayTarget>>,
}

impl InMemoryFileSystem {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_file(self, path: &str, content: &str) -> Self {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_string(), content.to_string());
        self
    }

    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.is_read_only = true;
        self
    }

    pub fn is_private(&self, path: &str) -> bool {
        self.private_paths
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(path)
    }

    pub fn content_of(&self, path: &str) -> Option<String> {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(path)
            .cloned()
    }
}

impl ScriptedCommandRunner {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_output(self, command_line: &str, stdout: &str) -> Self {
        self.script(
            command_line,
            CommandOutput {
                status: exit_status(0),
                stdout: stdout.to_string(),
                stderr: String::new(),
            },
        )
    }

    #[must_use]
    pub fn with_rejection(self, command_line: &str, stderr: &str) -> Self {
        self.script(
            command_line,
            CommandOutput {
                status: exit_status(1),
                stdout: String::new(),
                stderr: stderr.to_string(),
            },
        )
    }

    pub fn change_output(&self, command_line: &str, stdout: &str) {
        self.scripted_outputs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                command_line.to_string(),
                CommandOutput {
                    status: exit_status(0),
                    stdout: stdout.to_string(),
                    stderr: String::new(),
                },
            );
    }

    pub fn commands_run(&self) -> Vec<String> {
        self.commands_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn script(self, command_line: &str, output: CommandOutput) -> Self {
        self.scripted_outputs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(command_line.to_string(), output);
        self
    }
}

impl InMemoryRouteTable {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_default_gateway(mut self, gateway: IpAddr) -> Self {
        self.default_gateway = Some(gateway);
        self
    }

    #[must_use]
    pub const fn rejecting_destination(mut self, destination: IpNet) -> Self {
        self.rejected_destination = Some(destination);
        self
    }

    #[must_use]
    pub fn with_route(self, route: RouteEntry) -> Self {
        self.routes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(route);
        self
    }

    pub fn routes(&self) -> Vec<String> {
        self.routes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|route| format!("{} via {:?}", route.destination, route.target))
            .collect()
    }
}

impl InMemoryFirewall {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reject_with(&self, stderr: &str) {
        *self
            .rejection
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(stderr.to_string());
    }

    pub fn current_policy(&self) -> Option<FirewallPolicy> {
        self.policy
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn change_policy(&self, policy: FirewallPolicy) -> Result<()> {
        let rejection = self
            .rejection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(stderr) = rejection {
            return Err(TunnelError::KillSwitchCommandRejected {
                command: "firewall",
                status: exit_status(1),
                stderr,
            }
            .into());
        }
        *self.policy.lock().unwrap_or_else(PoisonError::into_inner) = Some(policy);
        Ok(())
    }
}

impl InMemoryDialer {
    pub fn unreachable() -> Self {
        Self::default()
    }

    pub fn reaching(upstream: DuplexStream) -> Self {
        Self {
            upstream: Mutex::new(Some(upstream)),
            dialed_targets: Mutex::new(Vec::new()),
        }
    }

    pub fn dialed_targets(&self) -> Vec<RelayTarget> {
        self.dialed_targets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl FileSystem for InMemoryFileSystem {
    fn read_to_string(&self, path: &str) -> IoResult<String> {
        self.content_of(path)
            .ok_or_else(|| IoError::new(ErrorKind::NotFound, format!("{path} does not exist")))
    }

    fn write(&self, path: &str, content: &str) -> IoResult<()> {
        if self.is_read_only {
            return Err(IoError::new(
                ErrorKind::PermissionDenied,
                format!("{path} is read-only"),
            ));
        }
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_string(), content.to_string());
        Ok(())
    }

    fn write_private(&self, path: &str, content: &str) -> IoResult<()> {
        self.write(path, content)?;
        self.private_paths
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_string());
        Ok(())
    }

    fn remove_file(&self, path: &str) -> IoResult<()> {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(path)
            .map(|_| ())
            .ok_or_else(|| IoError::new(ErrorKind::NotFound, format!("{path} does not exist")))
    }
}

impl CommandRunner for ScriptedCommandRunner {
    fn run(&self, program: &str, arguments: &[String]) -> IoResult<CommandOutput> {
        let command_line = format!("{program} {}", arguments.join(" "));
        let scripted_output = self
            .scripted_outputs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&command_line)
            .cloned();
        self.commands_run
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(command_line);
        Ok(scripted_output.unwrap_or_else(|| CommandOutput {
            status: exit_status(0),
            stdout: String::new(),
            stderr: String::new(),
        }))
    }
}

#[async_trait]
impl RouteTable for InMemoryRouteTable {
    async fn find_default_gateway(&self) -> IoResult<Option<IpAddr>> {
        Ok(self.default_gateway)
    }

    async fn add(&self, route: &RouteEntry) -> IoResult<()> {
        if self.rejected_destination == Some(route.destination) {
            return Err(IoError::new(
                ErrorKind::PermissionDenied,
                format!("{} was rejected", route.destination),
            ));
        }
        let mut routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        let is_already_present = routes.contains(route);
        if !is_already_present {
            routes.push(*route);
        }
        drop(routes);
        if is_already_present {
            return Err(IoError::from(ErrorKind::AlreadyExists));
        }
        Ok(())
    }

    async fn delete(&self, route: &RouteEntry) -> IoResult<()> {
        let mut routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        let is_present = routes.contains(route);
        routes.retain(|existing_route| existing_route != route);
        drop(routes);
        if !is_present {
            return Err(IoError::from(ErrorKind::NotFound));
        }
        Ok(())
    }
}

impl Firewall for InMemoryFirewall {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()> {
        self.change_policy(FirewallPolicy::Closed {
            passage: passage.cloned(),
        })
    }

    fn remove_rules(&self) -> Result<()> {
        self.change_policy(FirewallPolicy::Open)
    }
}

#[async_trait]
impl UpstreamDialer for InMemoryDialer {
    type Stream = DuplexStream;

    async fn dial(&self, target: &RelayTarget) -> IoResult<DuplexStream> {
        self.dialed_targets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(target.clone());
        self.upstream
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .ok_or_else(|| {
                IoError::new(
                    ErrorKind::ConnectionRefused,
                    "the cloud host is unreachable",
                )
            })
    }
}

#[cfg(unix)]
fn exit_status(code: i32) -> ExitStatus {
    ExitStatus::from_raw(code << 8)
}

#[cfg(windows)]
fn exit_status(code: u32) -> ExitStatus {
    ExitStatus::from_raw(code)
}
