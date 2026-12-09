use jiff::Timestamp;

use crate::{
    cloud_provider::{CapacityMode, CloudProviderName, InstanceInfo, InstanceState, PricingInfo},
    storage::ledger::LedgerEntry,
    tunnel::ConnectedInstance,
};

const LAUNCH_TIME: Timestamp = Timestamp::constant(1_767_225_600, 0);

#[must_use]
pub fn build_instance() -> InstanceInfo {
    InstanceInfo {
        id: "i-0123456789abcdef0".to_string(),
        name: None,
        region: "eu-west-3".to_string(),
        state: InstanceState::Running,
        error_reason: None,
        public_ip_v4: "203.0.113.10".to_string(),
        public_ip_v6: "2001:db8::10".to_string(),
        provider: CloudProviderName::Aws,
        instance_type: "t3.micro".to_string(),
        launched_at: Some(LAUNCH_TIME),
        spawn_id: None,
        capacity_mode: CapacityMode::OnDemand,
    }
}

#[must_use]
pub fn build_ledger_entry() -> LedgerEntry {
    LedgerEntry {
        instance_id: "i-0123456789abcdef0".to_string(),
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        instance_type: "t3.micro".to_string(),
        capacity_mode: CapacityMode::OnDemand,
        launched_at: LAUNCH_TIME,
        terminated_at: None,
        idle_since: None,
        setup_complete: true,
        bytes_sent: 0,
        bytes_received: 0,
        pricing: None,
    }
}

#[must_use]
pub const fn build_pricing() -> PricingInfo {
    PricingInfo {
        hourly_rate: 0.0118,
        ip_hourly_rate: 0.005,
        egress_rate_per_gb: 0.09,
        storage_gb: 8.0,
        storage_rate_per_gb_month: 0.08,
    }
}

#[must_use]
pub fn build_connected_instance() -> ConnectedInstance {
    ConnectedInstance {
        instance_id: "i-0123456789abcdef0".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
    }
}
