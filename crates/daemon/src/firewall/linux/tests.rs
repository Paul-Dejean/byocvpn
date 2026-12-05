use std::{
    error::Error as StdError,
    net::{Ipv4Addr, Ipv6Addr},
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::ScriptedCommandRunner;

fn list_rules(commands: &[FirewallCommand], family_command: &str) -> Vec<String> {
    commands
        .iter()
        .filter(|firewall_command| firewall_command.command == family_command)
        .map(|firewall_command| firewall_command.arguments.join(" "))
        .collect()
}

fn build_passage(server_ip: IpAddr) -> TunnelPassage {
    TunnelPassage {
        server_ip,
        interface_name: "tun0".to_string(),
        local_addresses: Vec::new(),
    }
}

#[test]
fn passes_loopback_replies_dhcp_and_root_then_drops_when_ipv4_has_no_tunnel() {
    // When
    let commands = build_apply_commands(None);

    // Then
    assert_eq!(
        list_rules(&commands, "iptables"),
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
fn passes_dhcpv6_and_neighbour_discovery_then_drops_when_ipv6_has_no_tunnel() {
    // When
    let commands = build_apply_commands(None);

    // Then
    assert_eq!(
        list_rules(&commands, "ip6tables"),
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
fn passes_the_endpoint_and_the_interface_before_dropping_when_the_tunnel_endpoint_is_ipv4() {
    // Given
    let passage = build_passage(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)));

    // When
    let commands = build_apply_commands(Some(&passage));

    // Then
    assert_eq!(
        list_rules(&commands, "iptables"),
        [
            "-N BYOCVPN_OUT",
            "-N BYOCVPN_IN",
            "-A BYOCVPN_OUT -o lo -j ACCEPT",
            "-A BYOCVPN_IN -i lo -j ACCEPT",
            "-A BYOCVPN_IN -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT",
            "-A BYOCVPN_OUT -p udp --sport 68 --dport 67 -j ACCEPT",
            "-A BYOCVPN_IN -p udp --sport 67 --dport 68 -j ACCEPT",
            "-A BYOCVPN_OUT -m owner --uid-owner 0 -j ACCEPT",
            "-A BYOCVPN_OUT -d 203.0.113.10/32 -p udp --dport 51820 -j ACCEPT",
            "-A BYOCVPN_OUT -o tun0 -j ACCEPT",
            "-A BYOCVPN_IN -i tun0 -j ACCEPT",
            "-A BYOCVPN_OUT -j DROP",
            "-A BYOCVPN_IN -j DROP",
            "-I OUTPUT 1 -j BYOCVPN_OUT",
            "-I INPUT 1 -j BYOCVPN_IN",
        ]
    );
}

#[test]
fn passes_only_the_interface_on_ipv6_when_the_tunnel_endpoint_is_ipv4() {
    // Given
    let passage = build_passage(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)));

    // When
    let commands = build_apply_commands(Some(&passage));

    // Then
    let ipv6_rules = list_rules(&commands, "ip6tables");
    assert_eq!(
        ipv6_rules.get(14..16),
        Some(
            [
                "-A BYOCVPN_OUT -o tun0 -j ACCEPT".to_string(),
                "-A BYOCVPN_IN -i tun0 -j ACCEPT".to_string()
            ]
            .as_slice()
        )
    );
    assert_eq!(ipv6_rules.len(), 20);
}

#[test]
fn passes_the_endpoint_through_ip6tables_when_the_tunnel_endpoint_is_ipv6() {
    // Given
    let passage = build_passage(IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)));

    // When
    let commands = build_apply_commands(Some(&passage));

    // Then
    assert_eq!(
        list_rules(&commands, "ip6tables")
            .get(14)
            .map(String::as_str),
        Some("-A BYOCVPN_OUT -d 2001:db8::1/128 -p udp --dport 51820 -j ACCEPT")
    );
    assert_eq!(list_rules(&commands, "iptables").len(), 14);
}

#[test]
fn unhooks_and_deletes_the_current_and_the_legacy_chains_when_tearing_down_ipv4() {
    // When
    let commands = build_teardown_commands();

    // Then
    assert_eq!(
        list_rules(&commands, "iptables"),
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

#[test]
fn unhooks_and_deletes_the_current_and_the_legacy_chains_when_tearing_down_ipv6() {
    // When
    let commands = build_teardown_commands();

    // Then
    assert_eq!(
        list_rules(&commands, "ip6tables"),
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

#[test]
fn removes_previous_chains_then_builds_and_hooks_new_ones_when_closing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let firewall = IptablesFirewall::new(&runner);

    // When
    firewall.apply_closed_rules(None)?;

    // Then
    let commands_run = runner.commands_run();
    assert_eq!(commands_run.len(), 50);
    assert_eq!(
        commands_run.first().map(String::as_str),
        Some("iptables -D OUTPUT -j BYOCVPN_OUT")
    );
    assert_eq!(
        commands_run.get(20).map(String::as_str),
        Some("iptables -N BYOCVPN_OUT")
    );
    assert_eq!(
        commands_run.last().map(String::as_str),
        Some("ip6tables -I INPUT 1 -j BYOCVPN_IN")
    );
    Ok(())
}

#[test]
fn builds_the_chains_when_closing_with_no_previous_chain() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new()
        .with_rejection(
            "iptables -D OUTPUT -j BYOCVPN_OUT",
            "No chain/target/match by that name",
        )
        .with_rejection(
            "iptables -F BYOCVPN_OUT",
            "No chain/target/match by that name",
        );
    let firewall = IptablesFirewall::new(&runner);

    // When
    firewall.apply_closed_rules(None)?;

    // Then
    assert_eq!(
        runner.commands_run().last().map(String::as_str),
        Some("ip6tables -I INPUT 1 -j BYOCVPN_IN")
    );
    Ok(())
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the exit status text differs on Windows, where no firewall command is run"
)]
fn stops_at_the_first_rule_when_it_is_rejected() {
    // Given
    let runner = ScriptedCommandRunner::new()
        .with_rejection("iptables -N BYOCVPN_IN", "Chain already exists");
    let firewall = IptablesFirewall::new(&runner);

    // When
    let message = firewall
        .apply_closed_rules(None)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command iptables exited with exit status: 1: Chain already exists"
    );
    assert_eq!(
        runner.commands_run().last().map(String::as_str),
        Some("iptables -N BYOCVPN_IN")
    );
}

#[test]
fn removes_the_chains_of_both_families_when_opening() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let firewall = IptablesFirewall::new(&runner);

    // When
    firewall.remove_rules()?;

    // Then
    let commands_run = runner.commands_run();
    assert_eq!(commands_run.len(), 20);
    assert_eq!(
        commands_run.first().map(String::as_str),
        Some("iptables -D OUTPUT -j BYOCVPN_OUT")
    );
    assert_eq!(
        commands_run.last().map(String::as_str),
        Some("ip6tables -X BYOCVPN_KS")
    );
    Ok(())
}

#[test]
fn keeps_removing_the_other_chains_when_one_is_missing() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new().with_rejection(
        "iptables -D OUTPUT -j BYOCVPN_OUT",
        "No chain/target/match by that name",
    );
    let firewall = IptablesFirewall::new(&runner);

    // When
    firewall.remove_rules()?;

    // Then
    assert_eq!(runner.commands_run().len(), 20);
    Ok(())
}
