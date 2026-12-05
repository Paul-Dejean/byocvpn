use std::{
    io::{Error as IoError, Result as IoResult},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    process::{Command, Stdio},
    time::Duration,
};

use tokio::{net::TcpSocket, time::timeout};

const INTERNET_PROBE_ADDRESS: SocketAddr =
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), 443);
const INTERNET_PROBE_TIMEOUT: Duration = Duration::from_secs(4);

pub fn find_physical_interface() -> IoResult<String> {
    let route = read_command_output("ip", &["-o", "route", "get", "1.1.1.1"])?;
    let mut words = route.split_whitespace();
    words
        .find(|word| *word == "dev")
        .and_then(|_| words.next())
        .map(ToString::to_string)
        .ok_or_else(|| {
            IoError::other(format!(
                "no interface in the route to the internet: {route}"
            ))
        })
}

pub async fn can_reach_the_internet_through(interface_name: &str) -> IoResult<bool> {
    let socket = TcpSocket::new_v4()?;
    socket.bind_device(Some(interface_name.as_bytes()))?;
    Ok(timeout(
        INTERNET_PROBE_TIMEOUT,
        socket.connect(INTERNET_PROBE_ADDRESS),
    )
    .await
    .is_ok_and(|connection| connection.is_ok()))
}

pub fn delete_interface_with_address(address: &str) -> IoResult<()> {
    let addresses = read_command_output("ip", &["-o", "-4", "addr", "show"])?;
    let address_prefix = format!("{address}/");
    let interface_name = addresses
        .lines()
        .find(|line| {
            line.split_whitespace()
                .any(|word| word.starts_with(&address_prefix))
        })
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| IoError::other(format!("no interface has the address {address}")))?;
    let status = Command::new("sudo")
        .args(["-n", "ip", "link", "delete", interface_name])
        .stdin(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(IoError::other(format!(
            "ip link delete {interface_name} exited with {status}"
        )))
    }
}

fn read_command_output(program: &str, arguments: &[&str]) -> IoResult<String> {
    let output = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
