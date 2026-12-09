use async_trait::async_trait;
use byocvpn_core::{
    daemon::client::{DaemonClient, DaemonCommand},
    error::{DaemonError, Result},
};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Wry};
use tauri_plugin_android_vpn::{AndroidVpn, AndroidVpnExt};

use crate::platform::android::{
    convert_plugin_error,
    tunnel::{connect_tunnel, disconnect_tunnel, read_tunnel_metrics, read_tunnel_status},
};

#[derive(Debug)]
pub struct AndroidDaemonClient {
    vpn_service: AndroidVpn<Wry>,
}

#[async_trait]
impl DaemonClient for AndroidDaemonClient {
    async fn send_command(&self, command: DaemonCommand) -> Result<Value> {
        match command {
            DaemonCommand::Connect(connect_params) => {
                connect_tunnel(&self.vpn_service, *connect_params).await?;
                Ok(Value::Null)
            }
            DaemonCommand::Disconnect => {
                disconnect_tunnel(&self.vpn_service).await?;
                Ok(Value::Null)
            }
            DaemonCommand::Status => {
                serialize_response(&read_tunnel_status(&self.vpn_service).await?)
            }
            DaemonCommand::Stats => serialize_response(&read_tunnel_metrics().await?),
            DaemonCommand::HealthCheck => Ok(Value::Null),
            DaemonCommand::SetLockdown { .. } => Err(DaemonError::Unsupported {
                operation: "changing lockdown from the app",
            }
            .into()),
            DaemonCommand::GetLockdown => {
                let lockdown_status = self
                    .vpn_service
                    .read_lockdown_status()
                    .await
                    .map_err(convert_plugin_error)?;
                Ok(Value::Bool(lockdown_status.is_lockdown_enabled))
            }
        }
    }

    async fn is_daemon_running(&self) -> bool {
        true
    }
}

pub fn create_daemon_client(app_handle: &AppHandle) -> AndroidDaemonClient {
    AndroidDaemonClient {
        vpn_service: app_handle.android_vpn().clone(),
    }
}

fn serialize_response<T: Serialize>(response: &T) -> Result<Value> {
    Ok(serde_json::to_value(response)?)
}
