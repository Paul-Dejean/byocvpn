use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use serde_json::{Value, to_value};

use crate::{
    daemon::client::{DaemonClient, DaemonCommand},
    error::{DaemonError, Error, ErrorKind, ErrorPayload, Result},
    tunnel::{ConnectedInstance, TunnelState, VpnStatus},
};

#[derive(Debug, Clone)]
pub struct TestDaemonClient {
    state: Arc<Mutex<TestDaemonState>>,
}

#[derive(Debug)]
struct TestDaemonState {
    is_running: bool,
    status: VpnStatus,
    is_lockdown_enabled: bool,
    rejection: Option<String>,
    commands_received: Vec<DaemonCommand>,
}

impl TestDaemonClient {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(TestDaemonState {
                is_running: true,
                status: VpnStatus::disconnected(),
                is_lockdown_enabled: false,
                rejection: None,
                commands_received: Vec::new(),
            })),
        }
    }

    #[must_use]
    pub fn stopped(self) -> Self {
        self.lock().is_running = false;
        self
    }

    #[must_use]
    pub fn connected_to(self, instance: ConnectedInstance) -> Self {
        self.lock().status = build_connected_status(instance);
        self
    }

    #[must_use]
    pub fn with_status(self, status: VpnStatus) -> Self {
        self.lock().status = status;
        self
    }

    #[must_use]
    pub fn with_lockdown_enabled(self) -> Self {
        self.lock().is_lockdown_enabled = true;
        self
    }

    #[must_use]
    pub fn rejecting_commands(self, message: &str) -> Self {
        self.lock().rejection = Some(message.to_string());
        self
    }

    pub fn commands_received(&self) -> Vec<DaemonCommand> {
        self.lock().commands_received.clone()
    }

    pub fn status(&self) -> VpnStatus {
        self.lock().status.clone()
    }

    pub fn is_lockdown_enabled(&self) -> bool {
        self.lock().is_lockdown_enabled
    }

    fn lock(&self) -> MutexGuard<'_, TestDaemonState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for TestDaemonClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DaemonClient for TestDaemonClient {
    async fn send_command(&self, command: DaemonCommand) -> Result<Value> {
        let mut state = self.lock();
        if !state.is_running {
            return Err(DaemonError::NotRunning.into());
        }
        state.commands_received.push(command.clone());
        if let Some(message) = &state.rejection {
            return Err(Error::Remote(ErrorPayload {
                kind: ErrorKind::Daemon,
                message: message.clone(),
                detail: None,
                operation: None,
                code: None,
            }));
        }
        match command {
            DaemonCommand::Connect(params) => {
                state.status = build_connected_status(ConnectedInstance {
                    instance_id: params.instance_id,
                    public_ip_v4: params.public_ip_v4,
                    public_ip_v6: params.public_ip_v6,
                    region: params.region,
                    provider: params.provider,
                });
                Ok(Value::Null)
            }
            DaemonCommand::Disconnect => {
                state.status = VpnStatus::disconnected();
                Ok(Value::Null)
            }
            DaemonCommand::Status => Ok(to_value(&state.status)?),
            DaemonCommand::SetLockdown { enabled } => {
                state.is_lockdown_enabled = enabled;
                Ok(Value::Null)
            }
            DaemonCommand::GetLockdown => Ok(Value::Bool(state.is_lockdown_enabled)),
            DaemonCommand::Stats | DaemonCommand::HealthCheck => Ok(Value::Null),
        }
    }

    async fn is_daemon_running(&self) -> bool {
        self.lock().is_running
    }
}

fn build_connected_status(instance: ConnectedInstance) -> VpnStatus {
    VpnStatus {
        state: TunnelState::Connected,
        instance: Some(instance),
        ..VpnStatus::disconnected()
    }
}
