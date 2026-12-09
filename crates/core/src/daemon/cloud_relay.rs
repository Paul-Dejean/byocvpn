use std::{
    env::var_os,
    io::{Error as IoError, ErrorKind, Result as IoResult},
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

pub const PROXY_ENVIRONMENT_VARIABLE: &str = "HTTPS_PROXY";

const RELEASE_RELAY_PORT: u16 = 61820;
const DEVELOPMENT_RELAY_PORT: u16 = 61821;
const RESPONSE_HEAD_LIMIT: usize = 1024;
const RESPONSE_HEAD_TERMINATOR: &[u8] = b"\r\n\r\n";
const SUCCESS_STATUS_PREFIX: &str = "HTTP/1.1 200";

pub const fn get_relay_address() -> SocketAddr {
    let port = if cfg!(debug_assertions) {
        DEVELOPMENT_RELAY_PORT
    } else {
        RELEASE_RELAY_PORT
    };
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port)
}

pub fn build_relay_proxy_url() -> String {
    format!("http://{}", get_relay_address())
}

pub fn is_traffic_relayed() -> bool {
    let relay_proxy_url = build_relay_proxy_url();
    var_os(PROXY_ENVIRONMENT_VARIABLE)
        .is_some_and(|configured_proxy| configured_proxy == relay_proxy_url.as_str())
}

pub async fn connect_to_server(server_address: &str) -> IoResult<TcpStream> {
    if is_traffic_relayed() {
        connect_through_relay(server_address).await
    } else {
        TcpStream::connect(server_address).await
    }
}

pub fn build_connect_request(target_address: &str) -> String {
    format!("CONNECT {target_address} HTTP/1.1\r\nHost: {target_address}\r\n\r\n")
}

pub fn is_successful_connect_response(response_head: &[u8]) -> bool {
    String::from_utf8_lossy(response_head).starts_with(SUCCESS_STATUS_PREFIX)
}

async fn connect_through_relay(target_address: &str) -> IoResult<TcpStream> {
    let mut relay_stream = TcpStream::connect(get_relay_address()).await?;
    relay_stream
        .write_all(build_connect_request(target_address).as_bytes())
        .await?;

    let response_head = read_response_head(&mut relay_stream).await?;
    if !is_successful_connect_response(&response_head) {
        return Err(IoError::new(
            ErrorKind::ConnectionRefused,
            "the relay could not reach the server",
        ));
    }
    Ok(relay_stream)
}

async fn read_response_head(relay_stream: &mut TcpStream) -> IoResult<Vec<u8>> {
    let mut response_head = Vec::new();
    let mut next_byte = [0_u8; 1];
    while !response_head.ends_with(RESPONSE_HEAD_TERMINATOR) {
        if relay_stream.read(&mut next_byte).await? == 0 {
            return Err(IoError::new(
                ErrorKind::UnexpectedEof,
                "the relay closed the connection before answering",
            ));
        }
        response_head.extend(next_byte);
        if response_head.len() > RESPONSE_HEAD_LIMIT {
            return Err(IoError::new(
                ErrorKind::InvalidData,
                "the relay response head exceeds the size limit",
            ));
        }
    }
    Ok(response_head)
}

#[cfg(test)]
mod tests;
