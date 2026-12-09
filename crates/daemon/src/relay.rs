use std::{
    io::{Error as IoError, ErrorKind, Result as IoResult},
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use async_trait::async_trait;
use byocvpn_core::{daemon::cloud_relay::get_relay_address, managed_resources::WIREGUARD_PORT};
use hickory_resolver::{
    TokioResolver,
    config::{CLOUDFLARE, GOOGLE, ResolverConfig},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, copy_bidirectional},
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tracing::{debug, error, info, warn};

const HTTPS_PORT: u16 = 443;
const REQUEST_HEAD_LIMIT: usize = 8192;
const REQUEST_HEAD_TERMINATOR: &[u8] = b"\r\n\r\n";
const UPSTREAM_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_METHOD: &str = "CONNECT";
const CONNECTION_ESTABLISHED_RESPONSE: &[u8] = b"HTTP/1.1 200 Connection Established\r\n\r\n";
const BAD_GATEWAY_RESPONSE: &[u8] = b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n";
const ALLOWED_CLOUD_HOSTS: [&str; 4] = [
    "management.azure.com",
    "login.microsoftonline.com",
    "prices.azure.com",
    "apexapps.oracle.com",
];
const ALLOWED_CLOUD_HOST_SUFFIXES: [&str; 3] =
    [".amazonaws.com", ".googleapis.com", ".oraclecloud.com"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayTarget {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayRejection {
    MalformedRequest,
    MethodNotAllowed,
    HostNotAllowed,
    PortNotAllowed,
}

#[derive(Debug)]
pub struct ResolvingDialer {
    resolver: TokioResolver,
}

#[async_trait]
pub trait UpstreamDialer: Send + Sync {
    type Stream: AsyncRead + AsyncWrite + Unpin + Send;

    async fn dial(&self, target: &RelayTarget) -> IoResult<Self::Stream>;
}

impl RelayRejection {
    const fn response(self) -> &'static [u8] {
        match self {
            Self::MalformedRequest => b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n",
            Self::MethodNotAllowed => {
                b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n"
            }
            Self::HostNotAllowed | Self::PortNotAllowed => {
                b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n"
            }
        }
    }
}

impl ResolvingDialer {
    pub const fn new(resolver: TokioResolver) -> Self {
        Self { resolver }
    }
}

#[async_trait]
impl UpstreamDialer for ResolvingDialer {
    type Stream = TcpStream;

    async fn dial(&self, target: &RelayTarget) -> IoResult<TcpStream> {
        connect_upstream(target, &self.resolver).await
    }
}

pub async fn run_cloud_relay() {
    let relay_address = get_relay_address();
    let dialer = match build_resolver() {
        Ok(resolver) => Arc::new(ResolvingDialer::new(resolver)),
        Err(error) => {
            error!(%error, "failed to build the cloud relay resolver");
            return;
        }
    };
    let listener = match TcpListener::bind(relay_address).await {
        Ok(listener) => listener,
        Err(error) => {
            error!(%error, %relay_address, "failed to bind the cloud relay");
            return;
        }
    };
    info!(%relay_address, "cloud relay listening");
    accept_relay_connections(listener, dialer).await;
}

pub async fn relay_connection<C, D>(mut client: C, dialer: &D) -> IoResult<()>
where
    C: AsyncRead + AsyncWrite + Unpin,
    D: UpstreamDialer,
{
    let request_head = read_request_head(&mut client).await?;
    let target = match parse_connect_request(&request_head) {
        Ok(target) => target,
        Err(rejection) => {
            warn!(?rejection, "relay request rejected");
            client.write_all(rejection.response()).await?;
            return Ok(());
        }
    };

    let mut upstream = match dialer.dial(&target).await {
        Ok(upstream) => upstream,
        Err(error) => {
            warn!(%error, host = %target.host, "failed to reach the cloud host");
            client.write_all(BAD_GATEWAY_RESPONSE).await?;
            return Ok(());
        }
    };

    client.write_all(CONNECTION_ESTABLISHED_RESPONSE).await?;
    debug!(host = %target.host, "relaying");
    let (sent, received) = copy_bidirectional(&mut client, &mut upstream).await?;
    debug!(host = %target.host, sent, received, "relay connection closed");
    Ok(())
}

pub fn parse_connect_request(request_head: &str) -> Result<RelayTarget, RelayRejection> {
    let request_line = request_head
        .lines()
        .next()
        .ok_or(RelayRejection::MalformedRequest)?;
    let mut parts = request_line.split_ascii_whitespace();
    let method = parts.next().ok_or(RelayRejection::MalformedRequest)?;
    let authority = parts.next().ok_or(RelayRejection::MalformedRequest)?;
    if method != CONNECT_METHOD {
        return Err(RelayRejection::MethodNotAllowed);
    }

    let (host, port) = authority
        .rsplit_once(':')
        .ok_or(RelayRejection::MalformedRequest)?;
    let port = port
        .parse::<u16>()
        .map_err(|_error| RelayRejection::MalformedRequest)?;
    let host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();

    let allowed_port = if host.parse::<IpAddr>().is_ok() {
        WIREGUARD_PORT
    } else if is_allowed_cloud_host(&host) {
        HTTPS_PORT
    } else {
        return Err(RelayRejection::HostNotAllowed);
    };
    if port != allowed_port {
        return Err(RelayRejection::PortNotAllowed);
    }
    Ok(RelayTarget { host, port })
}

pub fn is_allowed_cloud_host(host: &str) -> bool {
    ALLOWED_CLOUD_HOSTS.contains(&host)
        || ALLOWED_CLOUD_HOST_SUFFIXES
            .iter()
            .any(|suffix| host.len() > suffix.len() && host.ends_with(suffix))
}

pub fn find_request_head_end(received: &[u8]) -> Option<usize> {
    received
        .windows(REQUEST_HEAD_TERMINATOR.len())
        .position(|window| window == REQUEST_HEAD_TERMINATOR)
        .map(|position| position + REQUEST_HEAD_TERMINATOR.len())
}

async fn accept_relay_connections<D>(listener: TcpListener, dialer: Arc<D>) -> !
where
    D: UpstreamDialer + 'static,
{
    loop {
        match listener.accept().await {
            Ok((client, _client_address)) => {
                let connection_dialer = Arc::clone(&dialer);
                drop(tokio::spawn(async move {
                    if let Err(error) = relay_connection(client, connection_dialer.as_ref()).await {
                        debug!(%error, "relay connection ended with an error");
                    }
                }));
            }
            Err(error) => warn!(%error, "failed to accept a relay connection"),
        }
    }
}

#[expect(
    clippy::default_trait_access,
    reason = "the runtime provider type is only reachable through a re-exported crate path that clippy::absolute_paths rejects"
)]
fn build_resolver() -> IoResult<TokioResolver> {
    let name_servers = CLOUDFLARE
        .udp_and_tcp()
        .chain(GOOGLE.udp_and_tcp())
        .collect();
    TokioResolver::builder_with_config(
        ResolverConfig::from_name_servers(name_servers),
        Default::default(),
    )
    .build()
    .map_err(IoError::other)
}

async fn read_request_head<C: AsyncRead + Unpin>(client: &mut C) -> IoResult<String> {
    let mut received = Vec::new();
    let mut chunk = [0_u8; 1024];
    loop {
        let read_length = client.read(&mut chunk).await?;
        if read_length == 0 {
            return Err(IoError::new(
                ErrorKind::UnexpectedEof,
                "connection closed before the request head ended",
            ));
        }
        received.extend(chunk.iter().take(read_length));
        if let Some(head_end) = find_request_head_end(&received) {
            received.truncate(head_end);
            return String::from_utf8(received)
                .map_err(|error| IoError::new(ErrorKind::InvalidData, error));
        }
        if received.len() > REQUEST_HEAD_LIMIT {
            return Err(IoError::new(
                ErrorKind::InvalidData,
                "request head exceeds the size limit",
            ));
        }
    }
}

async fn connect_upstream(target: &RelayTarget, resolver: &TokioResolver) -> IoResult<TcpStream> {
    let addresses = resolve_target_addresses(target, resolver).await?;

    let mut last_error = IoError::new(ErrorKind::NotFound, "the cloud host has no address");
    for address in addresses {
        let upstream_address = SocketAddr::new(address, target.port);
        match timeout(
            UPSTREAM_CONNECT_TIMEOUT,
            TcpStream::connect(upstream_address),
        )
        .await
        {
            Ok(Ok(upstream)) => return Ok(upstream),
            Ok(Err(error)) => last_error = error,
            Err(_elapsed) => {
                last_error = IoError::new(ErrorKind::TimedOut, "connecting timed out");
            }
        }
    }
    Err(last_error)
}

async fn resolve_target_addresses(
    target: &RelayTarget,
    resolver: &TokioResolver,
) -> IoResult<Vec<IpAddr>> {
    if let Ok(server_address) = target.host.parse::<IpAddr>() {
        return Ok(vec![server_address]);
    }
    let lookup = resolver
        .lookup_ip(format!("{}.", target.host))
        .await
        .map_err(IoError::other)?;
    Ok(lookup.iter().collect())
}

#[cfg(test)]
mod tests;
