use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProviderName;
use pretty_assertions::assert_eq;

use super::*;

#[test]
fn takes_identity_from_the_session_and_keys_from_the_config_when_building_connect_params()
-> StdResult<(), Box<dyn StdError>> {
    // Given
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

    // When
    let params = build_connect_params(persisted_session, wireguard_config);

    // Then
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
