use std::{
    io::{Error as IoError, Result as IoResult},
    time::Duration,
};

use tokio::time::{Instant, sleep};

use super::commands::{read_output, run_as_root, run_ignoring_failure};

const ADDED_SERVICE_NAME: &str = "byocvpn integration test";
const NO_DNS_SERVERS_MARKER: &str = "There aren't any DNS Servers";
const DNS_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_INTERVAL: Duration = Duration::from_millis(250);

pub fn add_network_service() -> IoResult<String> {
    let hardware_port = find_first_hardware_port()?;
    run_as_root(&[
        "networksetup",
        "-createnetworkservice",
        ADDED_SERVICE_NAME,
        &hardware_port,
    ])?;
    Ok(ADDED_SERVICE_NAME.to_string())
}

pub fn remove_added_network_service() {
    run_ignoring_failure(
        "sudo",
        &[
            "-n",
            "networksetup",
            "-removenetworkservice",
            ADDED_SERVICE_NAME,
        ],
    );
}

pub async fn read_dns_servers_once_they_are_set(service: &str) -> IoResult<Vec<String>> {
    let deadline = Instant::now() + DNS_TIMEOUT;
    while Instant::now() < deadline {
        let dns_servers = read_dns_servers(service)?;
        if !dns_servers.is_empty() {
            return Ok(dns_servers);
        }
        sleep(POLL_INTERVAL).await;
    }
    Ok(Vec::new())
}

fn read_dns_servers(service: &str) -> IoResult<Vec<String>> {
    let listing = read_output("networksetup", &["-getdnsservers", service])?;
    if listing.contains(NO_DNS_SERVERS_MARKER) {
        return Ok(Vec::new());
    }
    Ok(listing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect())
}

fn find_first_hardware_port() -> IoResult<String> {
    read_output("networksetup", &["-listnetworkserviceorder"])?
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("(Hardware Port: ")
                .and_then(|rest| rest.split(", Device:").next())
                .map(ToString::to_string)
        })
        .ok_or_else(|| IoError::other("no hardware port found in the network service order"))
}
