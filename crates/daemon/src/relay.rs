use std::{
    io::{Error as IoError, ErrorKind, Result as IoResult},
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use byocvpn_core::{cloud_relay::get_relay_address, managed_resources::WIREGUARD_PORT};
use hickory_resolver::{
    TokioResolver,
    config::{CLOUDFLARE, GOOGLE, ResolverConfig},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional},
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

pub async fn run_cloud_relay() {
    let relay_address = get_relay_address();
    let resolver = match build_resolver() {
        Ok(resolver) => Arc::new(resolver),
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
    accept_relay_connections(listener, resolver).await;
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

async fn accept_relay_connections(listener: TcpListener, resolver: Arc<TokioResolver>) -> ! {
    loop {
        match listener.accept().await {
            Ok((client, _client_address)) => {
                let connection_resolver = Arc::clone(&resolver);
                drop(tokio::spawn(async move {
                    if let Err(error) = relay_connection(client, &connection_resolver).await {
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

async fn relay_connection(mut client: TcpStream, resolver: &TokioResolver) -> IoResult<()> {
    let request_head = read_request_head(&mut client).await?;
    let target = match parse_connect_request(&request_head) {
        Ok(target) => target,
        Err(rejection) => {
            warn!(?rejection, "relay request rejected");
            client.write_all(rejection.response()).await?;
            return Ok(());
        }
    };

    let mut upstream = match connect_upstream(&target, resolver).await {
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

async fn read_request_head(client: &mut TcpStream) -> IoResult<String> {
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
mod tests {
    use std::{error::Error as StdError, net::Ipv4Addr, result::Result as StdResult};

    use super::*;

    async fn start_test_relay() -> StdResult<SocketAddr, Box<dyn StdError>> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let relay_address = listener.local_addr()?;
        let resolver = Arc::new(build_resolver()?);
        drop(tokio::spawn(accept_relay_connections(listener, resolver)));
        Ok(relay_address)
    }

    async fn send_relay_request(
        relay_address: SocketAddr,
        request_line: &str,
    ) -> StdResult<String, Box<dyn StdError>> {
        let mut client = TcpStream::connect(relay_address).await?;
        client
            .write_all(format!("{request_line}\r\n\r\n").as_bytes())
            .await?;
        let mut response = [0_u8; 64];
        let response_length = client.read(&mut response).await?;
        let status_line =
            String::from_utf8_lossy(response.get(..response_length).unwrap_or_default())
                .lines()
                .next()
                .unwrap_or_default()
                .to_string();
        Ok(status_line)
    }

    #[tokio::test]
    #[ignore = "binds local ports and reaches a cloud endpoint over the network"]
    async fn the_running_relay_forwards_cloud_hosts_and_refuses_the_rest()
    -> StdResult<(), Box<dyn StdError>> {
        let relay_address = start_test_relay().await?;

        assert_eq!(
            send_relay_request(relay_address, "CONNECT sts.amazonaws.com:443 HTTP/1.1").await?,
            "HTTP/1.1 200 Connection Established"
        );
        assert_eq!(
            send_relay_request(relay_address, "CONNECT example.com:443 HTTP/1.1").await?,
            "HTTP/1.1 403 Forbidden"
        );

        let status_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, WIREGUARD_PORT)).await?;
        drop(tokio::spawn(async move {
            if let Ok((mut server_side, _client_address)) = status_listener.accept().await {
                let _write_outcome = server_side.write_all(br#"{"status":"ready"}"#).await;
            }
        }));
        let mut probe = TcpStream::connect(relay_address).await?;
        probe
            .write_all(b"CONNECT 127.0.0.1:51820 HTTP/1.1\r\n\r\n")
            .await?;
        let mut relayed = String::new();
        probe.read_to_string(&mut relayed).await?;

        assert_eq!(
            relayed,
            "HTTP/1.1 200 Connection Established\r\n\r\n{\"status\":\"ready\"}"
        );
        Ok(())
    }

    fn parse(request_line: &str) -> Result<RelayTarget, RelayRejection> {
        parse_connect_request(&format!("{request_line}\r\nHost: ignored\r\n\r\n"))
    }

    #[test]
    fn a_connect_to_a_cloud_api_is_accepted() {
        assert_eq!(
            parse("CONNECT ec2.us-east-1.amazonaws.com:443 HTTP/1.1"),
            Ok(RelayTarget {
                host: "ec2.us-east-1.amazonaws.com".to_string(),
                port: 443
            })
        );
    }

    #[test]
    fn every_provider_endpoint_the_app_uses_is_allowed() {
        for host in [
            "ec2.eu-west-3.amazonaws.com",
            "sts.amazonaws.com",
            "iam.amazonaws.com",
            "api.pricing.us-east-1.amazonaws.com",
            "management.azure.com",
            "login.microsoftonline.com",
            "prices.azure.com",
            "compute.googleapis.com",
            "oauth2.googleapis.com",
            "www.googleapis.com",
            "cloudbilling.googleapis.com",
            "iaas.eu-paris-1.oraclecloud.com",
            "identity.eu-paris-1.oraclecloud.com",
            "apexapps.oracle.com",
        ] {
            assert!(is_allowed_cloud_host(host), "{host} should be allowed");
        }
    }

    #[test]
    fn hosts_outside_the_cloud_providers_are_refused() {
        for host in [
            "example.com",
            "amazonaws.com",
            "amazonaws.com.example.com",
            "evilamazonaws.com",
            "ipinfo.io",
            "api.github.com",
            "203.0.113.10",
            "oracle.com",
        ] {
            assert!(!is_allowed_cloud_host(host), "{host} should be refused");
        }
        assert_eq!(
            parse("CONNECT example.com:443 HTTP/1.1"),
            Err(RelayRejection::HostNotAllowed)
        );
    }

    #[test]
    fn a_server_address_is_relayed_on_the_status_port_only() {
        assert_eq!(
            parse("CONNECT 203.0.113.10:51820 HTTP/1.1"),
            Ok(RelayTarget {
                host: "203.0.113.10".to_string(),
                port: 51820
            })
        );
        assert_eq!(
            parse("CONNECT [2001:db8::1]:51820 HTTP/1.1"),
            Ok(RelayTarget {
                host: "2001:db8::1".to_string(),
                port: 51820
            })
        );
        assert_eq!(
            parse("CONNECT 203.0.113.10:443 HTTP/1.1"),
            Err(RelayRejection::PortNotAllowed)
        );
        assert_eq!(
            parse("CONNECT ec2.us-east-1.amazonaws.com:51820 HTTP/1.1"),
            Err(RelayRejection::PortNotAllowed)
        );
    }

    #[test]
    fn the_host_is_matched_without_regard_to_case() {
        assert_eq!(
            parse("CONNECT Management.Azure.COM:443 HTTP/1.1").map(|target| target.host),
            Ok("management.azure.com".to_string())
        );
    }

    #[test]
    fn only_the_https_port_is_relayed() {
        assert_eq!(
            parse("CONNECT management.azure.com:80 HTTP/1.1"),
            Err(RelayRejection::PortNotAllowed)
        );
    }

    #[test]
    fn plain_http_methods_are_refused() {
        assert_eq!(
            parse("GET http://management.azure.com/ HTTP/1.1"),
            Err(RelayRejection::MethodNotAllowed)
        );
    }

    #[test]
    fn a_request_without_a_port_or_an_authority_is_malformed() {
        assert_eq!(
            parse("CONNECT management.azure.com HTTP/1.1"),
            Err(RelayRejection::MalformedRequest)
        );
        assert_eq!(
            parse("CONNECT management.azure.com:https HTTP/1.1"),
            Err(RelayRejection::MalformedRequest)
        );
        assert_eq!(parse("CONNECT"), Err(RelayRejection::MalformedRequest));
        assert_eq!(
            parse_connect_request(""),
            Err(RelayRejection::MalformedRequest)
        );
    }

    #[test]
    fn the_request_head_ends_after_the_first_blank_line() {
        assert_eq!(find_request_head_end(b"CONNECT a:443 HTTP/1.1\r\n"), None);
        assert_eq!(
            find_request_head_end(b"CONNECT a:443 HTTP/1.1\r\n\r\nextra"),
            Some(26)
        );
    }

    #[test]
    fn each_rejection_answers_with_its_own_status() {
        let status_line = |rejection: RelayRejection| {
            String::from_utf8_lossy(rejection.response())
                .lines()
                .next()
                .map(str::to_string)
        };

        assert_eq!(
            status_line(RelayRejection::MalformedRequest),
            Some("HTTP/1.1 400 Bad Request".to_string())
        );
        assert_eq!(
            status_line(RelayRejection::MethodNotAllowed),
            Some("HTTP/1.1 405 Method Not Allowed".to_string())
        );
        assert_eq!(
            status_line(RelayRejection::HostNotAllowed),
            Some("HTTP/1.1 403 Forbidden".to_string())
        );
        assert_eq!(
            status_line(RelayRejection::PortNotAllowed),
            Some("HTTP/1.1 403 Forbidden".to_string())
        );
    }
}
