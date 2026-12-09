use serde::{Deserialize, Serialize};

use crate::cloud_provider::CloudProviderName;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TunnelMetrics {
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub bytes_sent: u64,
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub bytes_received: u64,
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub packets_sent: u64,
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub packets_received: u64,
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub upload_rate: u64,
    #[cfg_attr(feature = "specta", specta(type = u32))]
    pub download_rate: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct ConnectedInstance {
    pub instance_id: String,
    pub public_ip_v4: Option<String>,
    pub public_ip_v6: Option<String>,
    pub region: String,
    pub provider: CloudProviderName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum TunnelState {
    #[default]
    Disconnected,
    Connected,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct VpnStatus {
    pub state: TunnelState,
    pub instance: Option<ConnectedInstance>,
    pub metrics: Option<TunnelMetrics>,
    #[cfg_attr(feature = "specta", specta(type = Option<u32>))]
    pub connected_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection_error: Option<String>,
}

impl VpnStatus {
    pub const fn disconnected() -> Self {
        Self {
            state: TunnelState::Disconnected,
            instance: None,
            metrics: None,
            connected_at: None,
            connection_error: None,
        }
    }

    pub const fn is_connected(&self) -> bool {
        matches!(self.state, TunnelState::Connected)
    }

    pub const fn is_blocked(&self) -> bool {
        matches!(self.state, TunnelState::Blocked)
    }

    pub const fn has_session(&self) -> bool {
        self.is_connected() || self.is_blocked()
    }
}

#[cfg(test)]
mod tests;
