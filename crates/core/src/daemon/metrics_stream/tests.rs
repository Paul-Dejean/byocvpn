mod persistence;

use std::{
    error::Error as StdError,
    result::Result as StdResult,
    sync::{Arc, atomic::AtomicU64},
    thread,
};

use super::*;

fn build_metrics_status(bytes_sent: u64, bytes_received: u64) -> VpnStatus {
    VpnStatus {
        state: TunnelState::Connected,
        instance: None,
        metrics: Some(TunnelMetrics {
            bytes_sent,
            bytes_received,
            ..TunnelMetrics::default()
        }),
        connected_at: None,
        connection_error: None,
    }
}
