use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::SystemTime,
};

use byocvpn_core::{
    daemon_client::VpnConnectParams,
    error::{Result, TunnelError},
    ipc::{IpcSocket, IpcStream, metrics_socket_path},
    tunnel::{
        ConnectedInstance, TUNNEL_MTU, Tunnel, TunnelMetrics, TunnelRateTracker,
        create_wireguard_tunnel,
    },
};
use futures::StreamExt;
use ipnet::IpNet;
use net_route::Handle as RouteHandle;
use tokio::{
    net::UdpSocket,
    sync::{RwLock, watch},
    task::JoinHandle,
    time::{Duration, interval},
};
use tracing::{debug, error, info, instrument, warn};
use tun_rs::{AsyncDevice, DeviceBuilder};

use crate::{
    firewall::TunnelPassage,
    routing::{
        dns::{
            DnsConfigurator, SystemDnsOverride, monitor::MonitoredDnsOverride,
            system_dns_configurator, watch_system_dns_settings,
        },
        route_table::{RouteTable, system_route_table},
        routes::{add_vpn_routes, update_server_host_route},
    },
    tunnel_manager::{TunnelHandle, lock_tunnel_manager},
    vpn::{
        disconnect::{stop_tunnel_tasks, tear_down_tunnel},
        protection,
        session::{self, PersistedSession},
    },
};

struct RoutingSetup {
    route_monitor_task: JoinHandle<()>,
    route_monitor_shutdown: watch::Sender<()>,
    dns_override_guard: Option<SystemDnsOverride>,
}

struct TunnelSetup {
    tun: AsyncDevice,
    interface_index: u32,
    interface_name: String,
    private_key: Vec<u8>,
    public_key: Vec<u8>,
    server_endpoint: SocketAddr,
    dns_servers: Vec<String>,
    connected_instance: ConnectedInstance,
}

struct RunningTunnel {
    shutdown: watch::Sender<()>,
    task: JoinHandle<()>,
    metrics: Arc<RwLock<TunnelMetrics>>,
    metrics_task: JoinHandle<()>,
    metrics_shutdown: watch::Sender<()>,
}

#[instrument(
    name = "connect",
    skip_all,
    fields(instance_id = %params.instance_id, region = %params.region, provider = %params.provider)
)]
pub async fn connect_vpn(params: VpnConnectParams) -> Result<()> {
    let VpnConnectParams {
        instance_id,
        private_key,
        public_key,
        server_endpoint,
        private_ipv4,
        private_ipv6,
        dns_servers,
        region,
        provider,
        public_ip_v4,
        public_ip_v6,
    } = params;

    info!("connecting");
    ensure_no_tunnel_running()?;
    discard_dropped_tunnel().await?;

    let (tun, interface_index) = setup_tun_device(private_ipv4, private_ipv6)?;
    let interface_name = tun
        .name()
        .unwrap_or_else(|_| format!("tun{interface_index}"));
    protection::protect_session(TunnelPassage {
        server_ip: server_endpoint.ip(),
        interface_name: interface_name.clone(),
        local_addresses: vec![private_ipv4.addr(), private_ipv6.addr()],
    })?;

    let connected_instance = ConnectedInstance {
        instance_id,
        public_ip_v4,
        public_ip_v6,
        region,
        provider,
    };
    persist_session(&connected_instance);

    let tunnel_setup = TunnelSetup {
        tun,
        interface_index,
        interface_name,
        private_key,
        public_key,
        server_endpoint,
        dns_servers,
        connected_instance,
    };
    match establish_tunnel(tunnel_setup).await {
        Ok(()) => {
            protection::mark_session_established();
            info!("connected");
            Ok(())
        }
        Err(error) => {
            protection::block_session();
            Err(error)
        }
    }
}

fn ensure_no_tunnel_running() -> Result<()> {
    let tunnel_already_running = lock_tunnel_manager()?
        .as_ref()
        .is_some_and(|handle| !handle.task.is_finished());
    if tunnel_already_running {
        return Err(TunnelError::AlreadyRunning.into());
    }
    Ok(())
}

async fn discard_dropped_tunnel() -> Result<()> {
    let dropped_tunnel = lock_tunnel_manager()?.take();
    if let Some(handle) = dropped_tunnel {
        debug!("discarding the dropped tunnel before reconnecting");
        tear_down_tunnel(handle).await;
    }
    Ok(())
}

async fn establish_tunnel(tunnel_setup: TunnelSetup) -> Result<()> {
    let TunnelSetup {
        tun,
        interface_index,
        interface_name,
        private_key,
        public_key,
        server_endpoint,
        dns_servers,
        connected_instance,
    } = tunnel_setup;
    let server_ip = server_endpoint.ip().to_string();

    let wireguard_tunnel = create_wireguard_tunnel(&private_key, &public_key)?;
    let udp = connect_udp_socket(server_endpoint).await?;
    let (shutdown_sender, shutdown_receiver) = watch::channel(());
    let running_tunnel = spawn_tunnel(
        Tunnel::new(tun, udp, wireguard_tunnel, shutdown_receiver),
        shutdown_sender,
    );

    let routing =
        match setup_routing(interface_index, &interface_name, &server_ip, &dns_servers).await {
            Ok(routing) => routing,
            Err(error) => {
                stop_tunnel_tasks(
                    running_tunnel.shutdown,
                    running_tunnel.task,
                    running_tunnel.metrics_shutdown,
                    running_tunnel.metrics_task,
                )
                .await;
                return Err(error);
            }
        };

    register_tunnel_handle(TunnelHandle {
        shutdown: running_tunnel.shutdown,
        task: running_tunnel.task,
        metrics: running_tunnel.metrics,
        metrics_task: running_tunnel.metrics_task,
        metrics_shutdown: running_tunnel.metrics_shutdown,
        route_monitor_task: routing.route_monitor_task,
        route_monitor_shutdown: routing.route_monitor_shutdown,
        dns_override_guard: routing.dns_override_guard,
        server_ip,
        interface_index,
        instance: Some(connected_instance),
        connected_at: SystemTime::now(),
    })
}

fn spawn_tunnel(mut tunnel: Tunnel, shutdown: watch::Sender<()>) -> RunningTunnel {
    let metrics = tunnel.get_metrics();
    let (metrics_shutdown, metrics_shutdown_receiver) = watch::channel(());
    let dropped_tunnel_signal = metrics_shutdown.clone();
    let task = tokio::spawn(async move {
        if let Err(error) = tunnel.run().await {
            error!(%error, "tunnel exited");
            protection::block_session();
            if dropped_tunnel_signal.send(()).is_err() {
                debug!("metrics streamer already stopped");
            }
        }
    });
    let metrics_task = spawn_metrics_task(Arc::clone(&metrics), metrics_shutdown_receiver);
    RunningTunnel {
        shutdown,
        task,
        metrics,
        metrics_task,
        metrics_shutdown,
    }
}

async fn setup_routing(
    interface_index: u32,
    interface_name: &str,
    server_ip: &str,
    dns_servers: &[String],
) -> Result<RoutingSetup> {
    debug!("adding VPN routes");
    add_vpn_routes(&system_route_table(), interface_index, server_ip).await?;
    let (route_monitor_shutdown, route_monitor_shutdown_receiver) = watch::channel(());
    let route_monitor_task =
        spawn_route_monitor_task(server_ip.to_string(), route_monitor_shutdown_receiver);
    Ok(RoutingSetup {
        route_monitor_task,
        route_monitor_shutdown,
        dns_override_guard: apply_dns_servers(interface_name, dns_servers),
    })
}

fn persist_session(connected_instance: &ConnectedInstance) {
    let persisted_session = PersistedSession {
        instance_id: connected_instance.instance_id.clone(),
        provider: connected_instance.provider,
        region: connected_instance.region.clone(),
        public_ip_v4: connected_instance.public_ip_v4.clone(),
        public_ip_v6: connected_instance.public_ip_v6.clone(),
    };
    if let Err(error) = session::write_session(&persisted_session) {
        warn!(%error, "failed to persist session");
    }
}

fn register_tunnel_handle(handle: TunnelHandle) -> Result<()> {
    *lock_tunnel_manager()? = Some(handle);
    Ok(())
}

fn setup_tun_device(private_ipv4: IpNet, private_ipv6: IpNet) -> Result<(AsyncDevice, u32)> {
    let tun = DeviceBuilder::new()
        .ipv4(private_ipv4.addr(), private_ipv4.prefix_len(), None)
        .ipv6(private_ipv6.addr(), private_ipv6.prefix_len())
        .mtu(TUNNEL_MTU)
        .build_async()
        .map_err(|source| TunnelError::TunDevice {
            operation: "create",
            source,
        })?;

    let interface_index = tun.if_index().map_err(|source| TunnelError::TunDevice {
        operation: "read the interface index of",
        source,
    })?;

    let interface_name = tun.name().unwrap_or_else(|_| "unknown".to_string());
    debug!(%interface_name, interface_index, "tun device created");
    Ok((tun, interface_index))
}

async fn connect_udp_socket(server_endpoint: SocketAddr) -> Result<UdpSocket> {
    let local = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0));

    let udp = UdpSocket::bind(local)
        .await
        .map_err(TunnelError::io("bind the UDP socket"))?;

    debug!(
        "UDP socket bound to {}",
        udp.local_addr()
            .map_err(TunnelError::io("read the UDP local address"))?
    );

    udp.connect(server_endpoint)
        .await
        .map_err(TunnelError::io("connect the UDP socket"))?;

    debug!(%server_endpoint, "udp socket connected");
    Ok(udp)
}

fn spawn_metrics_task(
    metrics: Arc<RwLock<TunnelMetrics>>,
    mut metrics_shutdown_rx: watch::Receiver<()>,
) -> JoinHandle<()> {
    let metrics_socket_path = metrics_socket_path();

    tokio::spawn(async move {
        let mut listener = match IpcSocket::bind(metrics_socket_path.clone()).await {
            Ok(listener) => {
                debug!(
                    "created metrics socket at {}",
                    metrics_socket_path.to_string_lossy()
                );
                listener
            }
            Err(error) => {
                warn!(%error, "failed to create metrics socket");
                return;
            }
        };

        let mut interval = interval(Duration::from_secs(1));
        let mut rate_tracker = TunnelRateTracker::new();
        let mut connected_stream: Option<IpcStream> = None;

        loop {
            tokio::select! {
                Ok(stream) = listener.accept() => {
                    debug!("client connected to metrics stream");
                    connected_stream = Some(stream);
                }

                _ = interval.tick() => {
                    if let Some(stream) = connected_stream.as_mut() {
                        let current_metrics = *metrics.read().await;
                        let snapshot = rate_tracker.sample(current_metrics);

                        if let Ok(json) = serde_json::to_string(&snapshot)
                            && (stream.write_all(json.as_bytes()).await.is_err()
                                || stream.write_all(b"\n").await.is_err())
                            {
                                debug!("client disconnected");
                                connected_stream = None;
                            }
                    }
                }

                _ = metrics_shutdown_rx.changed() => {
                    debug!("stopping metrics streamer");
                    break;
                }
            }
        }
    })
}

fn spawn_route_monitor_task(
    server_ip: String,
    mut route_monitor_shutdown_rx: watch::Receiver<()>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let route_handle = match RouteHandle::new() {
            Ok(handle) => handle,
            Err(error) => {
                warn!(%error, "failed to create route handle");
                return;
            }
        };

        let route_table = system_route_table();
        let mut last_gateway = route_table.default_gateway().await.ok().flatten();

        let stream = route_handle.route_listen_stream();
        futures::pin_mut!(stream);

        loop {
            tokio::select! {
                Some(_event) = StreamExt::next(&mut stream) => {
                    update_server_host_route(&route_table, &server_ip, &mut last_gateway).await;
                }
                _ = route_monitor_shutdown_rx.changed() => {
                    debug!("stopping");
                    break;
                }
            }
        }
    })
}

fn apply_dns_servers(interface_name: &str, dns_servers: &[String]) -> Option<SystemDnsOverride> {
    debug!(?dns_servers, "dns servers from config");

    if dns_servers.is_empty() {
        warn!("no dns servers in config, system dns unchanged");
        return None;
    }

    let as_refs: Vec<&str> = dns_servers.iter().map(String::as_str).collect();
    match system_dns_configurator().override_system_dns(interface_name, &as_refs) {
        Ok(guard) => {
            info!(servers = ?dns_servers, "dns servers applied");
            Some(MonitoredDnsOverride::start(
                guard,
                watch_system_dns_settings(),
            ))
        }
        Err(error) => {
            warn!(%error, "failed to apply DNS servers");
            None
        }
    }
}
