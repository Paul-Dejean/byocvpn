use std::{sync::Arc, time::SystemTime};

use byocvpn_core::{
    error::Result,
    tunnel::{ConnectedInstance, TunnelMetrics, TunnelState, VpnStatus},
};
use tokio::sync::RwLock;

use crate::{
    firewall::IS_ENFORCED, tunnel_manager::lock_tunnel_manager, vpn::protection::is_session_blocked,
};

struct TunnelSnapshot {
    is_running: bool,
    connected_at: Option<u64>,
    instance: Option<ConnectedInstance>,
    metrics: Arc<RwLock<TunnelMetrics>>,
}

pub async fn get_vpn_status() -> Result<VpnStatus> {
    let Some(snapshot) = take_tunnel_snapshot()? else {
        return Ok(VpnStatus {
            state: decide_tunnel_state(None, is_session_blocked(), IS_ENFORCED),
            ..VpnStatus::disconnected()
        });
    };

    Ok(VpnStatus {
        state: decide_tunnel_state(Some(snapshot.is_running), is_session_blocked(), IS_ENFORCED),
        instance: snapshot.instance,
        metrics: Some(*snapshot.metrics.read().await),
        connected_at: snapshot.connected_at,
        connection_error: None,
    })
}

pub const fn decide_tunnel_state(
    tunnel_is_running: Option<bool>,
    session_is_blocked: bool,
    firewall_is_enforced: bool,
) -> TunnelState {
    match (tunnel_is_running, session_is_blocked) {
        (Some(true), _) => TunnelState::Connected,
        (Some(false), _) | (None, true) if firewall_is_enforced => TunnelState::Blocked,
        _ => TunnelState::Disconnected,
    }
}

fn take_tunnel_snapshot() -> Result<Option<TunnelSnapshot>> {
    let manager = lock_tunnel_manager()?;

    Ok(manager.as_ref().map(|handle| TunnelSnapshot {
        is_running: !handle.task.is_finished(),
        connected_at: to_unix_seconds(handle.connected_at),
        instance: handle.instance.clone(),
        metrics: Arc::clone(&handle.metrics),
    }))
}

fn to_unix_seconds(time: SystemTime) -> Option<u64> {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult, time::Duration};

    use super::*;

    #[tokio::test]
    async fn status_without_a_tunnel_is_disconnected_with_no_details()
    -> StdResult<(), Box<dyn StdError>> {
        let status = get_vpn_status().await?;

        assert_eq!(status.state, TunnelState::Disconnected);
        assert_eq!(status.instance, None);
        assert_eq!(status.metrics, None);
        assert_eq!(status.connected_at, None);
        assert_eq!(status.connection_error, None);
        Ok(())
    }

    #[test]
    fn connection_time_is_reported_in_whole_unix_seconds() {
        let connected_at = SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_750);

        assert_eq!(to_unix_seconds(connected_at), Some(1_700_000_000));
        assert_eq!(
            to_unix_seconds(SystemTime::UNIX_EPOCH - Duration::from_secs(1)),
            None
        );
    }

    #[test]
    fn a_running_tunnel_is_connected() {
        assert_eq!(
            decide_tunnel_state(Some(true), false, true),
            TunnelState::Connected
        );
    }

    #[test]
    fn a_tunnel_that_stopped_by_itself_is_blocked() {
        assert_eq!(
            decide_tunnel_state(Some(false), false, true),
            TunnelState::Blocked
        );
    }

    #[test]
    fn a_session_that_never_got_its_tunnel_is_blocked() {
        assert_eq!(decide_tunnel_state(None, true, true), TunnelState::Blocked);
    }

    #[test]
    fn no_tunnel_and_no_blocked_session_is_disconnected() {
        assert_eq!(
            decide_tunnel_state(None, false, true),
            TunnelState::Disconnected
        );
    }

    #[test]
    fn without_an_enforced_firewall_a_dropped_tunnel_is_only_disconnected() {
        assert_eq!(
            decide_tunnel_state(Some(false), true, false),
            TunnelState::Disconnected
        );
        assert_eq!(
            decide_tunnel_state(None, true, false),
            TunnelState::Disconnected
        );
    }
}
