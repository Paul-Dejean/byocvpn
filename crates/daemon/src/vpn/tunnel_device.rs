use std::net::{Ipv4Addr, SocketAddr};

use byocvpn_core::{
    error::{Result, TunnelError},
    tunnel::TUNNEL_MTU,
};
use ipnet::IpNet;
use tokio::net::UdpSocket;
use tracing::debug;
use tun_rs::{AsyncDevice, DeviceBuilder};

pub fn setup_tun_device(private_ipv4: IpNet, private_ipv6: IpNet) -> Result<(AsyncDevice, u32)> {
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

pub async fn connect_udp_socket(server_endpoint: SocketAddr) -> Result<UdpSocket> {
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
