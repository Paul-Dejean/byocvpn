mod connect;
mod connect_target;
mod disconnect;
mod lockdown;
mod reconnect;
mod status;

use std::{
    error::Error as StdError,
    fs::{create_dir_all, write},
    result::Result as StdResult,
    sync::Arc,
};

use tempfile::tempdir;

use super::*;
use crate::{
    cloud_provider::InstanceInfo,
    test_support::{
        TestDaemonClient, TestProvider, TestProviderFactory, TestReadinessProbe,
        build_connected_instance, build_instance,
    },
    tunnel::{TunnelState, VpnStatus},
};

const CLIENT_CONFIG: &str = "\
[Interface]
PrivateKey = ERERERERERERERERERERERERERERERERERERERERERE=
Address = 10.66.66.2/24, fd86:ea04:1111::2/128
DNS = 10.66.66.1

[Peer]
PublicKey = IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=
Endpoint = 203.0.113.10:51820
AllowedIPs = 0.0.0.0/0, ::/0
";

fn build_connect_target() -> ConnectTarget {
    ConnectTarget {
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        instance_id: "i-0123456789abcdef0".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
    }
}
