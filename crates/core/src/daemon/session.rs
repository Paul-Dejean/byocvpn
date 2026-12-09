use tracing::debug;

use crate::{
    app_context::AppContext,
    cloud_provider::{CloudProviderName, InstanceInfo},
    daemon::client::{DaemonClient, DaemonCommand, VpnConnectParams, fetch_vpn_status},
    error::{DaemonError, Result},
    storage::data_directory::locate_wireguard_config_file,
    tunnel::ConnectedInstance,
    wireguard_config::parse_wireguard_config,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectTarget {
    pub provider: CloudProviderName,
    pub region: String,
    pub instance_id: String,
    pub public_ip_v4: Option<String>,
    pub public_ip_v6: Option<String>,
}

impl ConnectTarget {
    pub fn for_instance(instance: &InstanceInfo) -> Self {
        Self {
            provider: instance.provider,
            region: instance.region.clone(),
            instance_id: instance.id.clone(),
            public_ip_v4: read_address_if_present(&instance.public_ip_v4),
            public_ip_v6: read_address_if_present(&instance.public_ip_v6),
        }
    }
}

impl From<ConnectedInstance> for ConnectTarget {
    fn from(connected_instance: ConnectedInstance) -> Self {
        Self {
            provider: connected_instance.provider,
            region: connected_instance.region,
            instance_id: connected_instance.instance_id,
            public_ip_v4: connected_instance.public_ip_v4,
            public_ip_v6: connected_instance.public_ip_v6,
        }
    }
}

pub async fn connect(context: &AppContext, target: ConnectTarget) -> Result<()> {
    let daemon_client = context.daemon_client.as_ref();
    reject_if_already_connected(daemon_client).await?;

    let wireguard_file_path = locate_wireguard_config_file(
        &context.data_directory,
        &target.provider,
        &target.region,
        &target.instance_id,
    )
    .await?;
    let wireguard_config = parse_wireguard_config(&wireguard_file_path.to_string_lossy()).await?;

    debug!("sending connect command to daemon");
    let response = daemon_client
        .send_command(DaemonCommand::Connect(Box::new(VpnConnectParams {
            instance_id: target.instance_id,
            private_key: wireguard_config.private_key,
            public_key: wireguard_config.public_key,
            server_endpoint: wireguard_config.server_endpoint,
            private_ipv4: wireguard_config.private_ipv4,
            private_ipv6: wireguard_config.private_ipv6,
            dns_servers: wireguard_config.dns_servers,
            region: target.region,
            provider: target.provider,
            public_ip_v4: target.public_ip_v4,
            public_ip_v6: target.public_ip_v6,
        })))
        .await?;
    debug!("daemon response: {response}");
    Ok(())
}

pub async fn reconnect(context: &AppContext) -> Result<()> {
    let status = fetch_vpn_status(context.daemon_client.as_ref()).await?;
    let dropped_instance = status.instance.ok_or(DaemonError::NoSessionToReconnect)?;
    connect(context, dropped_instance.into()).await
}

pub async fn disconnect(daemon_client: &dyn DaemonClient) -> Result<()> {
    if !daemon_client.is_daemon_running().await {
        return Err(DaemonError::NotRunning.into());
    }
    daemon_client
        .send_command(DaemonCommand::Disconnect)
        .await?;
    Ok(())
}

pub async fn set_lockdown(daemon_client: &dyn DaemonClient, enabled: bool) -> Result<()> {
    daemon_client
        .send_command(DaemonCommand::SetLockdown { enabled })
        .await?;
    Ok(())
}

pub async fn fetch_lockdown(daemon_client: &dyn DaemonClient) -> Result<bool> {
    if !daemon_client.is_daemon_running().await {
        return Ok(false);
    }
    let response = daemon_client
        .send_command(DaemonCommand::GetLockdown)
        .await?;
    Ok(serde_json::from_value(response)?)
}

async fn reject_if_already_connected(daemon_client: &dyn DaemonClient) -> Result<()> {
    let status = fetch_vpn_status(daemon_client).await?;
    let is_connected = status.is_connected();
    match status.instance.filter(|_| is_connected) {
        Some(connected_instance) => Err(DaemonError::AlreadyConnected {
            instance_id: connected_instance.instance_id,
        }
        .into()),
        None => Ok(()),
    }
}

fn read_address_if_present(address: &str) -> Option<String> {
    (!address.is_empty()).then(|| address.to_string())
}

#[cfg(test)]
mod tests;
