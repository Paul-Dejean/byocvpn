use std::{
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket as StandardUdpSocket},
    os::fd::{AsRawFd, RawFd},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use byocvpn_core::{
    daemon::client::VpnConnectParams,
    error::{InternalError, Result, TunnelError},
    tunnel::{
        ConnectedInstance, TUNNEL_MTU, Tunnel, TunnelMetrics, TunnelState, VpnStatus,
        create_wireguard_tunnel,
    },
};
use tauri::Wry;
use tauri_plugin_android_vpn::{AndroidVpn, TunnelInterfaceRequest};
use tokio::{
    net::UdpSocket,
    sync::{RwLock, watch},
    task::JoinHandle,
};
use tracing::{debug, error, info, warn};
use tun_rs::AsyncDevice;

use crate::platform::android::convert_plugin_error;

const VPN_SESSION_NAME: &str = "ByocVPN";

static ACTIVE_TUNNEL: Mutex<Option<ActiveTunnel>> = Mutex::new(None);
static SESSION_BLOCKED: AtomicBool = AtomicBool::new(false);

struct ActiveTunnel {
    shutdown: watch::Sender<()>,
    task: JoinHandle<()>,
    metrics: Arc<RwLock<TunnelMetrics>>,
    instance: ConnectedInstance,
    connected_at: SystemTime,
    interface_request: TunnelInterfaceRequest,
}

struct ActiveTunnelSnapshot {
    is_finished: bool,
    instance: ConnectedInstance,
    interface_request: TunnelInterfaceRequest,
    metrics: Arc<RwLock<TunnelMetrics>>,
    connected_at: SystemTime,
}

pub async fn connect_tunnel(
    vpn_service: &AndroidVpn<Wry>,
    connect_params: VpnConnectParams,
) -> Result<()> {
    if is_tunnel_running()? {
        return Err(TunnelError::AlreadyRunning.into());
    }

    info!(instance_id = %connect_params.instance_id, region = %connect_params.region, provider = %connect_params.provider, "connecting");

    vpn_service
        .request_permission()
        .await
        .map_err(convert_plugin_error)?;

    let interface_request = TunnelInterfaceRequest {
        session_name: VPN_SESSION_NAME.to_string(),
        addresses: vec![
            connect_params.private_ipv4.to_string(),
            connect_params.private_ipv6.to_string(),
        ],
        dns_servers: connect_params.dns_servers.clone(),
        mtu: TUNNEL_MTU,
    };
    let tunnel_file_descriptor = vpn_service
        .establish_tunnel_interface(interface_request.clone())
        .await
        .map_err(convert_plugin_error)?;

    match start_tunnel(
        vpn_service,
        tunnel_file_descriptor,
        connect_params,
        interface_request.clone(),
    )
    .await
    {
        Ok(active_tunnel) => {
            *lock_active_tunnel()? = Some(active_tunnel);
            SESSION_BLOCKED.store(false, Ordering::SeqCst);
            info!("connected");
            Ok(())
        }
        Err(error) => {
            block_session(vpn_service, interface_request).await;
            Err(error)
        }
    }
}

async fn block_session(vpn_service: &AndroidVpn<Wry>, interface_request: TunnelInterfaceRequest) {
    SESSION_BLOCKED.store(true, Ordering::SeqCst);
    match vpn_service
        .establish_blocking_interface(interface_request)
        .await
    {
        Ok(()) => info!("session blocked"),
        Err(error) => warn!(%error, "failed to establish the blocking interface"),
    }
}

pub async fn disconnect_tunnel(vpn_service: &AndroidVpn<Wry>) -> Result<()> {
    info!("disconnecting");
    let active_tunnel = lock_active_tunnel()?.take();

    match active_tunnel {
        Some(active_tunnel) => {
            if active_tunnel.shutdown.send(()).is_err() {
                debug!("tunnel task already stopped");
            }
            if let Err(error) = active_tunnel.task.await {
                warn!(?error, "tunnel task panicked while shutting down");
            }
        }
        None => warn!("no active tunnel in memory"),
    }

    vpn_service.stop().await.map_err(convert_plugin_error)?;
    SESSION_BLOCKED.store(false, Ordering::SeqCst);
    info!("disconnected");
    Ok(())
}

pub async fn read_tunnel_status(vpn_service: &AndroidVpn<Wry>) -> Result<VpnStatus> {
    let snapshot = read_active_tunnel_snapshot()?;
    let session_is_blocked = SESSION_BLOCKED.load(Ordering::SeqCst);
    if snapshot.is_none() && !session_is_blocked {
        return Ok(VpnStatus::disconnected());
    }

    let is_service_running = match vpn_service.is_running().await {
        Ok(is_running) => is_running,
        Err(error) => {
            warn!(%error, "failed to read the VPN service status");
            true
        }
    };
    if !is_service_running {
        return Ok(VpnStatus::disconnected());
    }

    let Some(snapshot) = snapshot else {
        return Ok(build_blocked_status(None));
    };
    if snapshot.is_finished || session_is_blocked {
        return Ok(build_blocked_status(Some(snapshot.instance)));
    }

    let connected_at = snapshot
        .connected_at
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs());

    Ok(VpnStatus {
        state: TunnelState::Connected,
        instance: Some(snapshot.instance),
        metrics: Some(*snapshot.metrics.read().await),
        connected_at,
        connection_error: None,
    })
}

pub async fn read_tunnel_metrics() -> Result<Option<TunnelMetrics>> {
    match read_active_tunnel_snapshot()? {
        Some(snapshot) => Ok(Some(*snapshot.metrics.read().await)),
        None => Ok(None),
    }
}

pub async fn block_dropped_session(vpn_service: &AndroidVpn<Wry>) {
    if SESSION_BLOCKED.load(Ordering::SeqCst) {
        return;
    }
    let interface_request = match read_active_tunnel_snapshot() {
        Ok(Some(snapshot)) => snapshot.interface_request,
        Ok(None) => return,
        Err(error) => {
            warn!(error = %error.describe(), "failed to read the dropped tunnel");
            return;
        }
    };
    block_session(vpn_service, interface_request).await;
}

async fn start_tunnel(
    vpn_service: &AndroidVpn<Wry>,
    tunnel_file_descriptor: RawFd,
    connect_params: VpnConnectParams,
    interface_request: TunnelInterfaceRequest,
) -> Result<ActiveTunnel> {
    let VpnConnectParams {
        instance_id,
        private_key,
        public_key,
        server_endpoint,
        region,
        provider,
        public_ip_v4,
        public_ip_v6,
        ..
    } = connect_params;

    let tun = unsafe { AsyncDevice::from_fd(tunnel_file_descriptor) }.map_err(|source| {
        TunnelError::TunDevice {
            operation: "open",
            source,
        }
    })?;
    let udp = connect_protected_udp_socket(vpn_service, server_endpoint).await?;
    let wireguard_tunnel = create_wireguard_tunnel(&private_key, &public_key)?;

    let (shutdown_sender, shutdown_receiver) = watch::channel(());
    let mut tunnel = Tunnel::new(tun, udp, wireguard_tunnel, shutdown_receiver);
    let metrics = tunnel.get_metrics();

    let task = tokio::spawn(async move {
        if let Err(error) = tunnel.run().await {
            error!(%error, "tunnel exited");
        }
    });

    Ok(ActiveTunnel {
        shutdown: shutdown_sender,
        task,
        metrics,
        instance: ConnectedInstance {
            instance_id,
            public_ip_v4,
            public_ip_v6,
            region,
            provider,
        },
        connected_at: SystemTime::now(),
        interface_request,
    })
}

async fn connect_protected_udp_socket(
    vpn_service: &AndroidVpn<Wry>,
    server_endpoint: SocketAddr,
) -> Result<UdpSocket> {
    let local_address = match server_endpoint {
        SocketAddr::V4(_) => SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
        SocketAddr::V6(_) => SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
    };

    let standard_socket =
        StandardUdpSocket::bind(local_address).map_err(TunnelError::io("bind the UDP socket"))?;

    vpn_service
        .protect_socket(standard_socket.as_raw_fd())
        .await
        .map_err(convert_plugin_error)?;

    standard_socket
        .set_nonblocking(true)
        .map_err(TunnelError::io("make the UDP socket non-blocking"))?;

    let socket =
        UdpSocket::from_std(standard_socket).map_err(TunnelError::io("register the UDP socket"))?;

    socket
        .connect(server_endpoint)
        .await
        .map_err(TunnelError::io("connect the UDP socket"))?;

    debug!(%server_endpoint, "udp socket connected");
    Ok(socket)
}

fn is_tunnel_running() -> Result<bool> {
    let mut active_tunnel = lock_active_tunnel()?;
    let is_running = active_tunnel
        .as_ref()
        .is_some_and(|tunnel| !tunnel.task.is_finished());
    if !is_running {
        *active_tunnel = None;
    }
    Ok(is_running)
}

fn read_active_tunnel_snapshot() -> Result<Option<ActiveTunnelSnapshot>> {
    Ok(lock_active_tunnel()?
        .as_ref()
        .map(|tunnel| ActiveTunnelSnapshot {
            is_finished: tunnel.task.is_finished(),
            instance: tunnel.instance.clone(),
            interface_request: tunnel.interface_request.clone(),
            metrics: Arc::clone(&tunnel.metrics),
            connected_at: tunnel.connected_at,
        }))
}

#[expect(
    clippy::map_err_ignore,
    reason = "a PoisonError carries the guard, not a cause worth chaining"
)]
fn lock_active_tunnel() -> Result<MutexGuard<'static, Option<ActiveTunnel>>> {
    ACTIVE_TUNNEL.lock().map_err(|_| {
        InternalError::MutexPoisoned {
            lock_name: "ACTIVE_TUNNEL",
        }
        .into()
    })
}

fn build_blocked_status(instance: Option<ConnectedInstance>) -> VpnStatus {
    VpnStatus {
        state: TunnelState::Blocked,
        instance,
        ..VpnStatus::disconnected()
    }
}
