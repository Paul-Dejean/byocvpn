use std::{
    io::{Error as IoError, ErrorKind, Result as IoResult},
    net::{IpAddr, Ipv4Addr, UdpSocket as StdUdpSocket},
    time::Duration,
};

use byocvpn_core::cloud_relay::get_relay_address;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, UdpSocket, lookup_host},
    time::timeout,
};

use super::commands::{run_as_root, run_ignoring_failure};

const INTERNET_PROBE_ADDRESS: &str = "1.1.1.1:443";
const INTERNET_PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const NAME_RESOLUTION_TIMEOUT: Duration = Duration::from_secs(8);
const RELAY_TIMEOUT: Duration = Duration::from_secs(20);
const HTTPS_PORT: u16 = 443;
pub const MACOS_SERVER_ADDRESS: &str = "10.99.99.1";
const RELAY_STATUS_LINE_LENGTH: usize = 12;

pub async fn can_reach_the_internet() -> bool {
    timeout(
        INTERNET_PROBE_TIMEOUT,
        TcpStream::connect(INTERNET_PROBE_ADDRESS),
    )
    .await
    .is_ok_and(|connection| connection.is_ok())
}

pub async fn can_resolve(host: &str) -> bool {
    timeout(NAME_RESOLUTION_TIMEOUT, lookup_host((host, HTTPS_PORT)))
        .await
        .is_ok_and(|addresses| addresses.is_ok_and(|mut addresses| addresses.next().is_some()))
}

pub async fn send_datagram(destination: &str) -> IoResult<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await?;
    socket.send_to(b"byocvpn", destination).await?;
    Ok(())
}

pub async fn request_relay_tunnel(target: &str) -> IoResult<String> {
    let exchange = async {
        let mut relay = TcpStream::connect(get_relay_address()).await?;
        relay
            .write_all(format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n").as_bytes())
            .await?;
        let mut status_line = [0_u8; RELAY_STATUS_LINE_LENGTH];
        relay.read_exact(&mut status_line).await?;
        Ok(String::from_utf8_lossy(&status_line).into_owned())
    };
    timeout(RELAY_TIMEOUT, exchange).await?
}

pub fn prepare_wireguard_server_address() -> IoResult<IpAddr> {
    if !cfg!(target_os = "macos") {
        return find_primary_address();
    }
    run_ignoring_failure(
        "sudo",
        &["-n", "ifconfig", "lo0", "-alias", MACOS_SERVER_ADDRESS],
    );
    run_as_root(&[
        "ifconfig",
        "lo0",
        "alias",
        MACOS_SERVER_ADDRESS,
        "netmask",
        "255.255.255.255",
    ])?;
    MACOS_SERVER_ADDRESS
        .parse()
        .map_err(|error| IoError::new(ErrorKind::InvalidInput, error))
}

fn find_primary_address() -> IoResult<IpAddr> {
    let socket = StdUdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.connect(INTERNET_PROBE_ADDRESS)?;
    Ok(socket.local_addr()?.ip())
}
