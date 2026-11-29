use std::{
    fs::{read_to_string, remove_file, write},
    io::ErrorKind,
    process::Command,
};

use byocvpn_core::{
    error::{Result, TunnelError},
    managed_resources::WIREGUARD_PORT,
};
use tracing::{debug, info};

use super::TunnelPassage;

const ANCHOR_NAME: &str = "byocvpn";
const ANCHOR_FILE: &str = "/tmp/byocvpn-killswitch.pf";
const ANCHOR_DIRECTIVE: &str = "anchor \"byocvpn\"";
const PF_CONF: &str = "/etc/pf.conf";
const PFCTL_COMMAND: &str = "pfctl";
const ALWAYS_ALLOWED_RULES: &str = "\
pass quick on lo0 all no state
block out all
block in all
pass out inet proto udp from any port 68 to any port 67
pass in inet proto udp from any port 67 to any port 68
pass out inet6 proto udp from any port 546 to any port 547
pass in inet6 proto udp from any port 547 to any port 546
pass inet6 proto icmp6 all icmp6-type { 133, 134, 135, 136 }
pass out proto { tcp, udp } all user root
";

pub fn apply_closed_rules(passage: Option<&TunnelPassage>) -> Result<()> {
    let anchor_rules = build_anchor_rules(passage);

    write(ANCHOR_FILE, &anchor_rules).map_err(|source| TunnelError::KillSwitchFile {
        operation: "write",
        path: ANCHOR_FILE,
        source,
    })?;

    ensure_anchor_in_pf_conf()?;
    run_pfctl(&["-a", ANCHOR_NAME, "-f", ANCHOR_FILE])?;
    enable_pf()?;

    info!(has_tunnel = passage.is_some(), "kill switch applied");
    Ok(())
}

pub fn remove_rules() -> Result<()> {
    run_pfctl(&["-a", ANCHOR_NAME, "-F", "all"])?;
    remove_anchor_from_pf_conf()?;
    if let Err(error) = remove_file(ANCHOR_FILE)
        && error.kind() != ErrorKind::NotFound
    {
        debug!(%error, "anchor file {ANCHOR_FILE} was not removed");
    }
    info!("kill switch removed");
    Ok(())
}

pub fn build_anchor_rules(passage: Option<&TunnelPassage>) -> String {
    let Some(passage) = passage else {
        return ALWAYS_ALLOWED_RULES.to_string();
    };
    let server_ip = passage.server_ip;
    let interface_name = &passage.interface_name;
    format!(
        "{ALWAYS_ALLOWED_RULES}pass out proto udp to {server_ip} port {WIREGUARD_PORT}\npass on {interface_name}\n"
    )
}

fn is_anchor_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed == ANCHOR_DIRECTIVE || trimmed.starts_with(&format!("{ANCHOR_DIRECTIVE} "))
}

fn ensure_anchor_in_pf_conf() -> Result<()> {
    let content = read_pf_conf()?;

    if content.lines().any(is_anchor_line) {
        return Ok(());
    }

    let updated = format!("{}\n{}\n", content.trim_end(), ANCHOR_DIRECTIVE);
    write_pf_conf(updated)?;

    run_pfctl(&["-f", PF_CONF])?;
    Ok(())
}

fn remove_anchor_from_pf_conf() -> Result<()> {
    let content = read_pf_conf()?;

    if !content.lines().any(is_anchor_line) {
        return Ok(());
    }

    let updated = content
        .lines()
        .filter(|line| !is_anchor_line(line))
        .collect::<Vec<_>>()
        .join("\n");

    write_pf_conf(format!("{updated}\n"))?;

    run_pfctl(&["-f", PF_CONF])?;
    Ok(())
}

fn enable_pf() -> Result<()> {
    let output = Command::new(PFCTL_COMMAND)
        .args(["-e"])
        .output()
        .map_err(|source| TunnelError::KillSwitchCommand {
            command: PFCTL_COMMAND,
            source,
        })?;
    if !output.status.success() {
        debug!(
            "pfctl -e exited with {}, pf is already enabled",
            output.status
        );
    }
    Ok(())
}

fn run_pfctl(args: &[&str]) -> Result<()> {
    let output = Command::new(PFCTL_COMMAND)
        .args(args)
        .output()
        .map_err(|source| TunnelError::KillSwitchCommand {
            command: PFCTL_COMMAND,
            source,
        })?;

    if !output.status.success() {
        return Err(TunnelError::KillSwitchCommandRejected {
            command: PFCTL_COMMAND,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        }
        .into());
    }
    Ok(())
}

fn read_pf_conf() -> Result<String> {
    read_to_string(PF_CONF).map_err(|source| {
        TunnelError::KillSwitchFile {
            operation: "read",
            path: PF_CONF,
            source,
        }
        .into()
    })
}

fn write_pf_conf(content: String) -> Result<()> {
    write(PF_CONF, content).map_err(|source| {
        TunnelError::KillSwitchFile {
            operation: "write",
            path: PF_CONF,
            source,
        }
        .into()
    })
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};

    use super::*;

    const CLOSED_RULES: &str = "\
pass quick on lo0 all no state
block out all
block in all
pass out inet proto udp from any port 68 to any port 67
pass in inet proto udp from any port 67 to any port 68
pass out inet6 proto udp from any port 546 to any port 547
pass in inet6 proto udp from any port 547 to any port 546
pass inet6 proto icmp6 all icmp6-type { 133, 134, 135, 136 }
pass out proto { tcp, udp } all user root
";

    #[test]
    fn rules_without_a_tunnel_block_everything_but_loopback_address_setup_and_the_daemon() {
        assert_eq!(build_anchor_rules(None), CLOSED_RULES);
    }

    #[test]
    fn rules_with_a_tunnel_also_pass_the_wireguard_endpoint_and_the_interface() {
        let passage = TunnelPassage {
            server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
            interface_name: "utun7".to_string(),
            local_addresses: Vec::new(),
        };

        assert_eq!(
            build_anchor_rules(Some(&passage)),
            format!("{CLOSED_RULES}pass out proto udp to 203.0.113.10 port 51820\npass on utun7\n")
        );
    }

    #[test]
    fn the_block_rules_come_before_every_pass_rule_that_reopens_traffic() {
        let rules = build_anchor_rules(None);
        let lines: Vec<&str> = rules.lines().collect();

        assert_eq!(lines.get(1).copied(), Some("block out all"));
        assert_eq!(lines.get(2).copied(), Some("block in all"));
        assert!(lines.iter().skip(3).all(|line| line.starts_with("pass ")));
    }

    #[test]
    fn an_anchor_line_is_recognised_with_or_without_trailing_options() {
        assert!(is_anchor_line("anchor \"byocvpn\""));
        assert!(is_anchor_line("  anchor \"byocvpn\" all"));
        assert!(!is_anchor_line("anchor \"byocvpn-other\""));
        assert!(!is_anchor_line("anchor \"com.apple/*\""));
    }
}
