use byocvpn_core::{
    daemon::client::VpnConnectParams,
    wireguard_config::{WireguardConfig, parse_wireguard_config},
};
use tracing::{info, warn};

use crate::{
    routing::dns::{DnsConfigurator, build_system_dns_configurator},
    storage::locate_daemon_storage,
    vpn::{
        connect::connect_vpn,
        protection,
        session::{self, PersistedSession},
    },
};

pub fn recover_interrupted_dns_override() {
    if let Err(error) = build_system_dns_configurator().recover_interrupted_override() {
        warn!(%error, "failed to recover the dns configuration");
    }
}

pub async fn try_restore_session() {
    let Some(persisted_session) = session::read_session() else {
        return;
    };
    let restore_instance_id = persisted_session.instance_id.clone();
    info!(instance_id = %restore_instance_id, "restoring persisted session");

    let Some(params) = load_connect_params(persisted_session).await else {
        protection::block_session();
        return;
    };

    match connect_vpn(params).await {
        Ok(()) => info!(instance_id = %restore_instance_id, "session restored"),
        Err(error) => {
            warn!(instance_id = %restore_instance_id, %error, "session restore failed");
            protection::block_session();
        }
    }
}

async fn load_connect_params(persisted_session: PersistedSession) -> Option<VpnConnectParams> {
    let resolved_path = match locate_daemon_storage() {
        Ok(storage) => {
            storage
                .prepare_wireguard_config_file(
                    &persisted_session.provider,
                    &persisted_session.region,
                    &persisted_session.instance_id,
                )
                .await
        }
        Err(error) => Err(error),
    };
    let config_path = match resolved_path {
        Ok(config_path) => config_path,
        Err(error) => {
            warn!(%error, "wireguard config path not resolved, session not restored");
            return None;
        }
    };

    if !config_path.exists() {
        warn!(path = %config_path.display(), "wireguard config not found, session not restored");
        return None;
    }

    let wireguard_config = match parse_wireguard_config(&config_path.to_string_lossy()).await {
        Ok(wireguard_config) => wireguard_config,
        Err(error) => {
            warn!(%error, "wireguard config not parsed, session not restored");
            return None;
        }
    };

    Some(build_connect_params(persisted_session, wireguard_config))
}

pub fn build_connect_params(
    persisted_session: PersistedSession,
    wireguard_config: WireguardConfig,
) -> VpnConnectParams {
    VpnConnectParams {
        instance_id: persisted_session.instance_id,
        private_key: wireguard_config.private_key,
        public_key: wireguard_config.public_key,
        server_endpoint: wireguard_config.server_endpoint,
        private_ipv4: wireguard_config.private_ipv4,
        private_ipv6: wireguard_config.private_ipv6,
        dns_servers: wireguard_config.dns_servers,
        region: persisted_session.region,
        provider: persisted_session.provider,
        public_ip_v4: persisted_session.public_ip_v4,
        public_ip_v6: persisted_session.public_ip_v6,
    }
}

#[cfg(test)]
mod tests;
