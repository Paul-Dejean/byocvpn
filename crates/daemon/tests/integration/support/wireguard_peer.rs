use std::{
    io::Result as IoResult,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use boringtun::{
    noise::{Tunn, TunnResult},
    x25519::{PublicKey, StaticSecret},
};
use tokio::{
    net::UdpSocket,
    sync::Mutex,
    task::JoinHandle,
    time::{Instant, sleep},
};

use super::network::prepare_wireguard_server_address;

const CLIENT_PRIVATE_KEY: [u8; 32] = [0x11; 32];
const SERVER_PRIVATE_KEY: [u8; 32] = [0x22; 32];
const WIREGUARD_PORT: u16 = 51820;
const PACKET_BUFFER_LENGTH: usize = 2048;
const WAIT_TIMEOUT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const TCP_PROTOCOL: u8 = 6;
const UDP_PROTOCOL: u8 = 17;
const IPV4_HEADER_WORD_LENGTH: usize = 4;
const IPV6_HEADER_LENGTH: usize = 40;

#[derive(Default)]
struct Observations {
    session_established: bool,
    destinations: Vec<String>,
}

pub struct WireguardPeer {
    endpoint: SocketAddr,
    observations: Arc<Mutex<Observations>>,
    serving: JoinHandle<()>,
}

impl WireguardPeer {
    pub async fn start() -> IoResult<Self> {
        let endpoint = SocketAddr::new(prepare_wireguard_server_address()?, WIREGUARD_PORT);
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, WIREGUARD_PORT)).await?;
        let observations = Arc::new(Mutex::new(Observations::default()));
        let serving = tokio::spawn(serve(socket, Arc::clone(&observations)));
        Ok(Self {
            endpoint,
            observations,
            serving,
        })
    }

    pub const fn endpoint(&self) -> SocketAddr {
        self.endpoint
    }

    pub fn client_private_key() -> Vec<u8> {
        CLIENT_PRIVATE_KEY.to_vec()
    }

    pub fn public_key() -> Vec<u8> {
        PublicKey::from(&StaticSecret::from(SERVER_PRIVATE_KEY))
            .as_bytes()
            .to_vec()
    }

    pub fn build_client_config(&self) -> String {
        format!(
            "[Interface]\nPrivateKey = {}\nAddress = 10.66.66.2/24, fd42:42:42::2/64\nDNS = 10.66.66.1\n\n[Peer]\nPublicKey = {}\nEndpoint = {}\n",
            STANDARD.encode(CLIENT_PRIVATE_KEY),
            STANDARD.encode(Self::public_key()),
            self.endpoint
        )
    }

    pub async fn establishes_a_session(&self) -> bool {
        let deadline = Instant::now() + WAIT_TIMEOUT;
        while Instant::now() < deadline {
            if self.observations.lock().await.session_established {
                return true;
            }
            sleep(POLL_INTERVAL).await;
        }
        false
    }

    pub async fn receives_a_packet_for(&self, destination: &str) -> bool {
        let deadline = Instant::now() + WAIT_TIMEOUT;
        while Instant::now() < deadline {
            let was_received = self
                .observations
                .lock()
                .await
                .destinations
                .iter()
                .any(|received_destination| received_destination == destination);
            if was_received {
                return true;
            }
            sleep(POLL_INTERVAL).await;
        }
        false
    }
}

impl Drop for WireguardPeer {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

async fn serve(socket: UdpSocket, observations: Arc<Mutex<Observations>>) {
    let mut wireguard = Tunn::new(
        StaticSecret::from(SERVER_PRIVATE_KEY),
        PublicKey::from(&StaticSecret::from(CLIENT_PRIVATE_KEY)),
        None,
        None,
        1,
        None,
    );
    let mut received = [0_u8; PACKET_BUFFER_LENGTH];
    let mut decrypted = [0_u8; PACKET_BUFFER_LENGTH];

    while let Ok((length, client_address)) = socket.recv_from(&mut received).await {
        let Some(datagram) = received.get(..length) else {
            continue;
        };
        match wireguard.decapsulate(Some(client_address.ip()), datagram, &mut decrypted) {
            TunnResult::WriteToNetwork(reply) => {
                drop(socket.send_to(reply, client_address).await);
                while let TunnResult::WriteToNetwork(queued_reply) =
                    wireguard.decapsulate(None, &[], &mut decrypted)
                {
                    drop(socket.send_to(queued_reply, client_address).await);
                }
            }
            TunnResult::WriteToTunnelV4(packet, _) | TunnResult::WriteToTunnelV6(packet, _) => {
                let mut observations = observations.lock().await;
                observations.session_established = true;
                observations
                    .destinations
                    .extend(describe_destination(packet));
            }
            TunnResult::Done => observations.lock().await.session_established = true,
            TunnResult::Err(_) => {}
        }
    }
}

fn describe_destination(packet: &[u8]) -> Option<String> {
    let first_byte = *packet.first()?;
    match first_byte >> 4 {
        4 => {
            let header_length = usize::from(first_byte & 0x0f) * IPV4_HEADER_WORD_LENGTH;
            let address = Ipv4Addr::from(<[u8; 4]>::try_from(packet.get(16..20)?).ok()?);
            let protocol = *packet.get(9)?;
            Some(format_destination(
                IpAddr::V4(address),
                read_destination_port(packet, protocol, header_length),
            ))
        }
        6 => {
            let address = Ipv6Addr::from(<[u8; 16]>::try_from(packet.get(24..40)?).ok()?);
            let next_header = *packet.get(6)?;
            Some(format_destination(
                IpAddr::V6(address),
                read_destination_port(packet, next_header, IPV6_HEADER_LENGTH),
            ))
        }
        _ => None,
    }
}

fn read_destination_port(packet: &[u8], protocol: u8, header_length: usize) -> Option<u16> {
    if protocol != TCP_PROTOCOL && protocol != UDP_PROTOCOL {
        return None;
    }
    let port_bytes = packet.get(header_length + 2..header_length + 4)?;
    Some(u16::from_be_bytes(<[u8; 2]>::try_from(port_bytes).ok()?))
}

fn format_destination(address: IpAddr, port: Option<u16>) -> String {
    port.map_or_else(
        || address.to_string(),
        |port| SocketAddr::new(address, port).to_string(),
    )
}
