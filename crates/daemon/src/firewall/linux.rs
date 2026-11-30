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
mod tests {
    use std::{
        error::Error as StdError,
        net::{Ipv4Addr, Ipv6Addr},
        result::Result as StdResult,
    };

    use mockall::Sequence;

    use super::*;
    use crate::system::{
        command::{CommandOutput, MockCommandRunner},
        test_support::{expect_command, failed_output, successful_output},
    };

    fn render(commands: &[FirewallCommand], family_command: &str) -> Vec<String> {
        commands
            .iter()
            .filter(|firewall_command| firewall_command.command == family_command)
            .map(|firewall_command| firewall_command.arguments.join(" "))
            .collect()
    }

    fn sample_passage() -> TunnelPassage {
        TunnelPassage {
            server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
            interface_name: "tun0".to_string(),
            local_addresses: Vec::new(),
        }
    }

    fn expect_firewall_commands(
        runner: &mut MockCommandRunner,
        sequence: &mut Sequence,
        commands: &[FirewallCommand],
        output: &CommandOutput,
    ) {
        for firewall_command in commands {
            let arguments: Vec<&str> = firewall_command
                .arguments
                .iter()
                .map(String::as_str)
                .collect();
            expect_command(
                runner,
                sequence,
                firewall_command.command,
                &arguments,
                output.clone(),
            );
        }
    }

    #[test]
    fn ipv4_rules_without_a_tunnel_pass_loopback_replies_dhcp_and_root_then_drop() {
        assert_eq!(
            render(&build_apply_commands(None), "iptables"),
            [
                "-N BYOCVPN_OUT",
                "-N BYOCVPN_IN",
                "-A BYOCVPN_OUT -o lo -j ACCEPT",
                "-A BYOCVPN_IN -i lo -j ACCEPT",
                "-A BYOCVPN_IN -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT",
                "-A BYOCVPN_OUT -p udp --sport 68 --dport 67 -j ACCEPT",
                "-A BYOCVPN_IN -p udp --sport 67 --dport 68 -j ACCEPT",
                "-A BYOCVPN_OUT -m owner --uid-owner 0 -j ACCEPT",
                "-A BYOCVPN_OUT -j DROP",
                "-A BYOCVPN_IN -j DROP",
                "-I OUTPUT 1 -j BYOCVPN_OUT",
                "-I INPUT 1 -j BYOCVPN_IN",
            ]
        );
    }

    #[test]
    fn ipv6_rules_without_a_tunnel_pass_dhcpv6_and_neighbour_discovery_then_drop() {
        assert_eq!(
            render(&build_apply_commands(None), "ip6tables"),
            [
                "-N BYOCVPN_OUT",
                "-N BYOCVPN_IN",
                "-A BYOCVPN_OUT -o lo -j ACCEPT",
                "-A BYOCVPN_IN -i lo -j ACCEPT",
                "-A BYOCVPN_IN -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT",
                "-A BYOCVPN_OUT -p udp --sport 546 --dport 547 -j ACCEPT",
                "-A BYOCVPN_IN -p udp --sport 547 --dport 546 -j ACCEPT",
                "-A BYOCVPN_OUT -p icmpv6 --icmpv6-type 133 -j ACCEPT",
                "-A BYOCVPN_OUT -p icmpv6 --icmpv6-type 135 -j ACCEPT",
                "-A BYOCVPN_OUT -p icmpv6 --icmpv6-type 136 -j ACCEPT",
                "-A BYOCVPN_IN -p icmpv6 --icmpv6-type 134 -j ACCEPT",
                "-A BYOCVPN_IN -p icmpv6 --icmpv6-type 135 -j ACCEPT",
                "-A BYOCVPN_IN -p icmpv6 --icmpv6-type 136 -j ACCEPT",
                "-A BYOCVPN_OUT -m owner --uid-owner 0 -j ACCEPT",
                "-A BYOCVPN_OUT -j DROP",
                "-A BYOCVPN_IN -j DROP",
                "-I OUTPUT 1 -j BYOCVPN_OUT",
                "-I INPUT 1 -j BYOCVPN_IN",
            ]
        );
    }

    #[test]
    fn a_tunnel_adds_the_endpoint_to_its_own_family_and_the_interface_to_both() {
        let commands = build_apply_commands(Some(&sample_passage()));
        let ipv4_rules = render(&commands, "iptables");
        let ipv6_rules = render(&commands, "ip6tables");

        assert!(ipv4_rules.contains(
            &"-A BYOCVPN_OUT -d 203.0.113.10/32 -p udp --dport 51820 -j ACCEPT".to_string()
        ));
        assert!(!ipv6_rules.iter().any(|rule| rule.contains("51820")));
        for rules in [&ipv4_rules, &ipv6_rules] {
            assert!(rules.contains(&"-A BYOCVPN_OUT -o tun0 -j ACCEPT".to_string()));
            assert!(rules.contains(&"-A BYOCVPN_IN -i tun0 -j ACCEPT".to_string()));
        }
    }

    #[test]
    fn an_ipv6_endpoint_is_passed_by_ip6tables_only() {
        let passage = TunnelPassage {
            server_ip: IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)),
            interface_name: "tun0".to_string(),
            local_addresses: Vec::new(),
        };
        let commands = build_apply_commands(Some(&passage));

        assert!(render(&commands, "ip6tables").contains(
            &"-A BYOCVPN_OUT -d 2001:db8::1/128 -p udp --dport 51820 -j ACCEPT".to_string()
        ));
        assert!(
            !render(&commands, "iptables")
                .iter()
                .any(|rule| rule.contains("51820"))
        );
    }

    #[test]
    fn every_chain_ends_with_its_drop_rule_before_it_is_hooked() {
        for family_command in ["iptables", "ip6tables"] {
            let rules = render(
                &build_apply_commands(Some(&sample_passage())),
                family_command,
            );
            let tail: Vec<&str> = rules.iter().rev().take(4).map(String::as_str).collect();

            assert_eq!(
                tail,
                [
                    "-I INPUT 1 -j BYOCVPN_IN",
                    "-I OUTPUT 1 -j BYOCVPN_OUT",
                    "-A BYOCVPN_IN -j DROP",
                    "-A BYOCVPN_OUT -j DROP",
                ]
            );
        }
    }

    #[test]
    fn teardown_unhooks_and_deletes_the_current_and_the_legacy_chains_for_both_families() {
        let commands = build_teardown_commands();

        for family_command in ["iptables", "ip6tables"] {
            assert_eq!(
                render(&commands, family_command),
                [
                    "-D OUTPUT -j BYOCVPN_OUT",
                    "-D INPUT -j BYOCVPN_IN",
                    "-F BYOCVPN_OUT",
                    "-X BYOCVPN_OUT",
                    "-F BYOCVPN_IN",
                    "-X BYOCVPN_IN",
                    "-D OUTPUT -j BYOCVPN_KS",
                    "-D INPUT -j BYOCVPN_KS",
                    "-F BYOCVPN_KS",
                    "-X BYOCVPN_KS",
                ]
            );
        }
    }

    #[test]
    fn closing_tears_down_any_previous_chains_before_building_them()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_firewall_commands(
            &mut runner,
            &mut sequence,
            &build_teardown_commands(),
            &failed_output("No chain/target/match by that name"),
        );
        expect_firewall_commands(
            &mut runner,
            &mut sequence,
            &build_apply_commands(Some(&sample_passage())),
            &successful_output(""),
        );
        let firewall = IptablesFirewall::new(runner);

        firewall.apply_closed_rules(Some(&sample_passage()))?;
        Ok(())
    }

    #[test]
    fn closing_stops_at_the_first_rejected_rule() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_firewall_commands(
            &mut runner,
            &mut sequence,
            &build_teardown_commands(),
            &successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "iptables",
            &["-N", "BYOCVPN_OUT"],
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "iptables",
            &["-N", "BYOCVPN_IN"],
            failed_output("Chain already exists"),
        );
        let firewall = IptablesFirewall::new(runner);

        let message = firewall
            .apply_closed_rules(None)
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("Chain already exists"), "{message}");
    }

    #[test]
    fn opening_ignores_missing_chains() -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_firewall_commands(
            &mut runner,
            &mut sequence,
            &build_teardown_commands(),
            &failed_output("No chain/target/match by that name"),
        );
        let firewall = IptablesFirewall::new(runner);

        firewall.remove_rules()?;
        Ok(())
    }
}
