use std::{
    env::temp_dir,
    fs::{read, read_to_string, remove_file},
    io::Result as IoResult,
};

use super::{commands::read_output, network::LOOPBACK_SERVER_ADDRESS};

const TUNNEL_ADDRESS: &str = "10.66.66.2";
const KILL_SWITCH_MARKER: &str = "byocvpn";
const WINDOWS_DNS_POLICY_KEY: &str =
    r"HKLM\SYSTEM\CurrentControlSet\Services\Dnscache\Parameters\DnsPolicyConfig";
const WINDOWS_ROUTES_SCRIPT: &str = "Get-NetRoute | ForEach-Object { \"$($_.DestinationPrefix) $($_.NextHop) $($_.InterfaceAlias)\" }";

pub fn read_kill_switch_rules() -> IoResult<Vec<String>> {
    let listing = if cfg!(target_os = "macos") {
        format!(
            "{}\n{}",
            read_output("sudo", &["-n", "pfctl", "-a", "byocvpn", "-sr"])?,
            keep_kill_switch_lines(&read_to_string("/etc/pf.conf")?)
        )
    } else if cfg!(target_os = "linux") {
        keep_kill_switch_lines(&format!(
            "{}\n{}",
            read_output("sudo", &["-n", "iptables", "-S"])?,
            read_output("sudo", &["-n", "ip6tables", "-S"])?
        ))
    } else {
        keep_kill_switch_lines(&read_windows_filters()?)
    };
    Ok(collect_sorted_lines(&listing))
}

pub fn read_routes() -> IoResult<Vec<String>> {
    let listing = if cfg!(target_os = "macos") {
        read_output("netstat", &["-rn"])?
            .lines()
            .filter_map(describe_macos_route)
            .collect::<Vec<String>>()
            .join("\n")
    } else if cfg!(target_os = "linux") {
        format!(
            "{}\n{}",
            read_output("ip", &["-4", "route", "show"])?,
            read_output("ip", &["-6", "route", "show"])?
        )
        .lines()
        .map(describe_linux_route)
        .collect::<Vec<String>>()
        .join("\n")
    } else {
        read_output(
            "powershell",
            &["-NoProfile", "-Command", WINDOWS_ROUTES_SCRIPT],
        )?
    };
    Ok(collect_sorted_lines(&listing))
}

pub fn read_dns_configuration() -> IoResult<Vec<String>> {
    let listing = if cfg!(target_os = "macos") {
        read_output("networksetup", &["-listallnetworkservices"])?
            .lines()
            .skip(1)
            .filter(|service| !service.starts_with('*'))
            .map(|service| {
                let servers = read_output("networksetup", &["-getdnsservers", service])?;
                Ok(format!(
                    "{service}: {}",
                    servers.split_whitespace().collect::<Vec<&str>>().join(" ")
                ))
            })
            .collect::<IoResult<Vec<String>>>()?
            .join("\n")
    } else if cfg!(target_os = "linux") {
        format!(
            "{}\n{}",
            read_output("resolvectl", &["dns"])?,
            read_output("resolvectl", &["domain"])?
        )
    } else {
        read_output("reg", &["query", WINDOWS_DNS_POLICY_KEY, "/s"])?
    };
    Ok(collect_sorted_lines(&listing))
}

pub fn is_routed_through_the_tunnel(destination: &str) -> IoResult<bool> {
    let Some(tunnel_interface) = find_tunnel_interface()? else {
        return Ok(false);
    };
    Ok(find_interface_towards(destination)?.as_deref() == Some(tunnel_interface.as_str()))
}

fn find_tunnel_interface() -> IoResult<Option<String>> {
    if cfg!(target_os = "macos") {
        let interfaces = read_output("ifconfig", &[])?;
        let mut current_interface = None;
        for line in interfaces.lines() {
            if !line.starts_with(char::is_whitespace) {
                current_interface = line.split(':').next().map(ToString::to_string);
            }
            let mut words = line.split_whitespace();
            if words.next() == Some("inet") && words.next() == Some(TUNNEL_ADDRESS) {
                return Ok(current_interface);
            }
        }
        return Ok(None);
    }
    if cfg!(target_os = "linux") {
        let address_prefix = format!("{TUNNEL_ADDRESS}/");
        return Ok(read_output("ip", &["-o", "-4", "addr", "show"])?
            .lines()
            .find(|line| {
                line.split_whitespace()
                    .any(|word| word.starts_with(&address_prefix))
            })
            .and_then(|line| line.split_whitespace().nth(1))
            .map(ToString::to_string));
    }
    let script =
        format!("(Get-NetIPAddress -IPAddress {TUNNEL_ADDRESS} -ErrorAction Stop).InterfaceAlias");
    Ok(read_first_line(&read_output(
        "powershell",
        &["-NoProfile", "-Command", &script],
    )?))
}

fn find_interface_towards(destination: &str) -> IoResult<Option<String>> {
    let is_ipv6 = destination.contains(':');
    if cfg!(target_os = "macos") {
        let family = if is_ipv6 { "-inet6" } else { "-inet" };
        return Ok(read_output("route", &["-n", "get", family, destination])?
            .lines()
            .find_map(|line| line.trim().strip_prefix("interface: "))
            .map(ToString::to_string));
    }
    if cfg!(target_os = "linux") {
        let family = if is_ipv6 { "-6" } else { "-4" };
        let route = read_output("ip", &[family, "-o", "route", "get", destination])?;
        let mut words = route.split_whitespace();
        return Ok(words
            .find(|word| *word == "dev")
            .and_then(|_| words.next())
            .map(ToString::to_string));
    }
    let script = format!(
        "(Find-NetRoute -RemoteIPAddress {destination} -ErrorAction Stop | Select-Object -First 1).InterfaceAlias"
    );
    Ok(read_first_line(&read_output(
        "powershell",
        &["-NoProfile", "-Command", &script],
    )?))
}

fn read_windows_filters() -> IoResult<String> {
    let export_path = temp_dir().join("byocvpn-integration-wfp-filters.xml");
    let export_argument = format!("file={}", export_path.display());
    read_output("netsh", &["wfp", "show", "filters", &export_argument])?;
    let exported: Vec<u8> = read(&export_path)?
        .into_iter()
        .filter(|byte| *byte != 0)
        .collect();
    drop(remove_file(&export_path));
    Ok(String::from_utf8_lossy(&exported).replace('>', ">\n"))
}

fn describe_macos_route(line: &str) -> Option<String> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [destination, gateway, flags, interface, ..] = fields.as_slice() else {
        return None;
    };
    let is_header = *destination == "Destination";
    let is_learned = flags.contains('L') || flags.contains('W');
    let is_for_the_test_server = line.contains(LOOPBACK_SERVER_ADDRESS);
    if is_header || is_learned || is_for_the_test_server {
        return None;
    }
    Some(format!("{destination} {gateway} {flags} {interface}"))
}

fn describe_linux_route(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    words
        .iter()
        .position(|word| *word == "expires")
        .and_then(|position| words.get(..position))
        .unwrap_or(&words)
        .join(" ")
}

fn keep_kill_switch_lines(listing: &str) -> String {
    listing
        .lines()
        .filter(|line| line.to_lowercase().contains(KILL_SWITCH_MARKER))
        .collect::<Vec<&str>>()
        .join("\n")
}

fn read_first_line(output: &str) -> Option<String> {
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToString::to_string)
}

fn collect_sorted_lines(listing: &str) -> Vec<String> {
    let mut lines: Vec<String> = listing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect();
    lines.sort();
    lines
}
