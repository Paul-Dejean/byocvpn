use byocvpn_core::{
    config::get_wireguard_config_file_path,
    daemon_client::VpnConnectParams,
    wireguard_config::{WireguardConfig, parse_wireguard_config},
};
use tracing::{info, warn};

use crate::vpn::{
    connect::connect_vpn,
    protection,
    session::{self, PersistedSession},
};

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
    let config_path = match get_wireguard_config_file_path(
        &persisted_session.provider,
        &persisted_session.region,
        &persisted_session.instance_id,
    )
    .await
    {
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
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult};

    use byocvpn_core::cloud_provider::CloudProviderName;

    use super::*;

    #[test]
    fn connect_params_take_identity_from_the_session_and_keys_from_the_config()
    -> StdResult<(), Box<dyn StdError>> {
        let persisted_session = PersistedSession {
            instance_id: "ocid1.instance.oc1.eu-paris-1.abc".to_string(),
            provider: CloudProviderName::Oracle,
            region: "eu-paris-1".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: Some("2001:db8::10".to_string()),
        };
        let wireguard_config = WireguardConfig {
            instance_id: "oracle-eu-paris-1-ocid1.instance.oc1.eu-paris-1.abc".to_string(),
            private_key: vec![1; 32],
            public_key: vec![2; 32],
            server_endpoint: "203.0.113.10:51820".parse()?,
            private_ipv4: "10.8.0.2/32".parse()?,
            private_ipv6: "fd00::2/128".parse()?,
            dns_servers: vec!["10.8.0.1".to_string()],
        };

        let params = build_connect_params(persisted_session, wireguard_config);

        assert_eq!(params.instance_id, "ocid1.instance.oc1.eu-paris-1.abc");
        assert_eq!(params.provider, CloudProviderName::Oracle);
        assert_eq!(params.region, "eu-paris-1");
        assert_eq!(params.public_ip_v4.as_deref(), Some("203.0.113.10"));
        assert_eq!(params.public_ip_v6.as_deref(), Some("2001:db8::10"));
        assert_eq!(params.private_key, vec![1; 32]);
        assert_eq!(params.public_key, vec![2; 32]);
        assert_eq!(params.server_endpoint.to_string(), "203.0.113.10:51820");
        assert_eq!(params.private_ipv4.to_string(), "10.8.0.2/32");
        assert_eq!(params.private_ipv6.to_string(), "fd00::2/128");
        assert_eq!(params.dns_servers, ["10.8.0.1"]);
        Ok(())
    }
}
