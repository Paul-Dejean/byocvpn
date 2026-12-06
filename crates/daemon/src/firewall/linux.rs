use std::net::IpAddr;

use byocvpn_core::{
    error::{Result, TunnelError},
    managed_resources::WIREGUARD_PORT,
};
use tracing::{debug, info};

use super::{Firewall, TunnelPassage};
use crate::system::command::CommandRunner;

const OUTPUT_CHAIN: &str = "BYOCVPN_OUT";
const INPUT_CHAIN: &str = "BYOCVPN_IN";
const LEGACY_CHAIN: &str = "BYOCVPN_KS";
const IPTABLES_COMMAND: &str = "iptables";
const IP6TABLES_COMMAND: &str = "ip6tables";
const ROOT_USER_ID: &str = "0";
const ROUTER_SOLICITATION: &str = "133";
const ROUTER_ADVERTISEMENT: &str = "134";
const NEIGHBOUR_SOLICITATION: &str = "135";
const NEIGHBOUR_ADVERTISEMENT: &str = "136";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressFamily {
    V4,
    V6,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirewallCommand {
    pub command: &'static str,
    pub arguments: Vec<String>,
}

#[derive(Debug)]
pub struct IptablesFirewall<R> {
    runner: R,
}

impl AddressFamily {
    const fn command(self) -> &'static str {
        match self {
            Self::V4 => IPTABLES_COMMAND,
            Self::V6 => IP6TABLES_COMMAND,
        }
    }

    const fn host_prefix_length(self) -> &'static str {
        match self {
            Self::V4 => "32",
            Self::V6 => "128",
        }
    }

    const fn matches(self, address: IpAddr) -> bool {
        matches!(
            (self, address),
            (Self::V4, IpAddr::V4(_)) | (Self::V6, IpAddr::V6(_))
        )
    }
}

impl<R: CommandRunner> IptablesFirewall<R> {
    pub const fn new(runner: R) -> Self {
        Self { runner }
    }

    fn remove_existing_rules(&self) {
        for firewall_command in build_teardown_commands() {
            if let Err(error) = self.run_firewall_command(&firewall_command) {
                debug!(
                    %error,
                    command = firewall_command.command,
                    arguments = %firewall_command.arguments.join(" "),
                    "firewall teardown step skipped"
                );
            }
        }
    }

    fn run_firewall_command(&self, firewall_command: &FirewallCommand) -> Result<()> {
        let output = self
            .runner
            .run(firewall_command.command, &firewall_command.arguments)
            .map_err(|source| TunnelError::KillSwitchCommand {
                command: firewall_command.command,
                source,
            })?;
        if !output.is_success() {
            return Err(TunnelError::KillSwitchCommandRejected {
                command: firewall_command.command,
                status: output.status,
                stderr: output.stderr.trim().to_string(),
            }
            .into());
        }
        Ok(())
    }
}

impl<R: CommandRunner> Firewall for IptablesFirewall<R> {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()> {
        self.remove_existing_rules();
        for firewall_command in build_apply_commands(passage) {
            self.run_firewall_command(&firewall_command)?;
        }
        info!(has_tunnel = passage.is_some(), "kill switch applied");
        Ok(())
    }

    fn remove_rules(&self) -> Result<()> {
        self.remove_existing_rules();
        info!("kill switch removed");
        Ok(())
    }
}

pub fn build_apply_commands(passage: Option<&TunnelPassage>) -> Vec<FirewallCommand> {
    [AddressFamily::V4, AddressFamily::V6]
        .into_iter()
        .flat_map(|family| build_family_commands(family, passage))
        .collect()
}

pub fn build_teardown_commands() -> Vec<FirewallCommand> {
    [AddressFamily::V4, AddressFamily::V6]
        .into_iter()
        .flat_map(|family| {
            let steps: [&[&str]; 10] = [
                &["-D", "OUTPUT", "-j", OUTPUT_CHAIN],
                &["-D", "INPUT", "-j", INPUT_CHAIN],
                &["-F", OUTPUT_CHAIN],
                &["-X", OUTPUT_CHAIN],
                &["-F", INPUT_CHAIN],
                &["-X", INPUT_CHAIN],
                &["-D", "OUTPUT", "-j", LEGACY_CHAIN],
                &["-D", "INPUT", "-j", LEGACY_CHAIN],
                &["-F", LEGACY_CHAIN],
                &["-X", LEGACY_CHAIN],
            ];
            steps
                .into_iter()
                .map(move |arguments| build_command(family, arguments))
        })
        .collect()
}

fn build_family_commands(
    family: AddressFamily,
    passage: Option<&TunnelPassage>,
) -> Vec<FirewallCommand> {
    let mut commands = vec![
        build_command(family, &["-N", OUTPUT_CHAIN]),
        build_command(family, &["-N", INPUT_CHAIN]),
        build_command(family, &["-A", OUTPUT_CHAIN, "-o", "lo", "-j", "ACCEPT"]),
        build_command(family, &["-A", INPUT_CHAIN, "-i", "lo", "-j", "ACCEPT"]),
        build_command(
            family,
            &[
                "-A",
                INPUT_CHAIN,
                "-m",
                "conntrack",
                "--ctstate",
                "ESTABLISHED,RELATED",
                "-j",
                "ACCEPT",
            ],
        ),
    ];
    commands.extend(build_address_setup_commands(family));
    commands.push(build_command(
        family,
        &[
            "-A",
            OUTPUT_CHAIN,
            "-m",
            "owner",
            "--uid-owner",
            ROOT_USER_ID,
            "-j",
            "ACCEPT",
        ],
    ));
    if let Some(passage) = passage {
        commands.extend(build_passage_commands(family, passage));
    }
    commands.extend([
        build_command(family, &["-A", OUTPUT_CHAIN, "-j", "DROP"]),
        build_command(family, &["-A", INPUT_CHAIN, "-j", "DROP"]),
        build_command(family, &["-I", "OUTPUT", "1", "-j", OUTPUT_CHAIN]),
        build_command(family, &["-I", "INPUT", "1", "-j", INPUT_CHAIN]),
    ]);
    commands
}

fn build_address_setup_commands(family: AddressFamily) -> Vec<FirewallCommand> {
    match family {
        AddressFamily::V4 => vec![
            build_udp_port_command(family, OUTPUT_CHAIN, "68", "67"),
            build_udp_port_command(family, INPUT_CHAIN, "67", "68"),
        ],
        AddressFamily::V6 => vec![
            build_udp_port_command(family, OUTPUT_CHAIN, "546", "547"),
            build_udp_port_command(family, INPUT_CHAIN, "547", "546"),
            build_neighbour_discovery_command(OUTPUT_CHAIN, ROUTER_SOLICITATION),
            build_neighbour_discovery_command(OUTPUT_CHAIN, NEIGHBOUR_SOLICITATION),
            build_neighbour_discovery_command(OUTPUT_CHAIN, NEIGHBOUR_ADVERTISEMENT),
            build_neighbour_discovery_command(INPUT_CHAIN, ROUTER_ADVERTISEMENT),
            build_neighbour_discovery_command(INPUT_CHAIN, NEIGHBOUR_SOLICITATION),
            build_neighbour_discovery_command(INPUT_CHAIN, NEIGHBOUR_ADVERTISEMENT),
        ],
    }
}

fn build_passage_commands(family: AddressFamily, passage: &TunnelPassage) -> Vec<FirewallCommand> {
    let interface_name = passage.interface_name.as_str();
    let mut commands = Vec::new();
    if family.matches(passage.server_ip) {
        let destination = format!("{}/{}", passage.server_ip, family.host_prefix_length());
        let wireguard_port = WIREGUARD_PORT.to_string();
        commands.push(build_command(
            family,
            &[
                "-A",
                OUTPUT_CHAIN,
                "-d",
                &destination,
                "-p",
                "udp",
                "--dport",
                &wireguard_port,
                "-j",
                "ACCEPT",
            ],
        ));
    }
    commands.extend([
        build_command(
            family,
            &["-A", OUTPUT_CHAIN, "-o", interface_name, "-j", "ACCEPT"],
        ),
        build_command(
            family,
            &["-A", INPUT_CHAIN, "-i", interface_name, "-j", "ACCEPT"],
        ),
    ]);
    commands
}

fn build_udp_port_command(
    family: AddressFamily,
    chain: &str,
    source_port: &str,
    destination_port: &str,
) -> FirewallCommand {
    build_command(
        family,
        &[
            "-A",
            chain,
            "-p",
            "udp",
            "--sport",
            source_port,
            "--dport",
            destination_port,
            "-j",
            "ACCEPT",
        ],
    )
}

fn build_neighbour_discovery_command(chain: &str, icmpv6_type: &str) -> FirewallCommand {
    build_command(
        AddressFamily::V6,
        &[
            "-A",
            chain,
            "-p",
            "icmpv6",
            "--icmpv6-type",
            icmpv6_type,
            "-j",
            "ACCEPT",
        ],
    )
}

fn build_command(family: AddressFamily, arguments: &[&str]) -> FirewallCommand {
    FirewallCommand {
        command: family.command(),
        arguments: arguments
            .iter()
            .map(|argument| (*argument).to_string())
            .collect(),
    }
}

#[cfg(test)]
mod tests;
