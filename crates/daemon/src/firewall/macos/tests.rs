use std::{
    error::Error as StdError,
    net::{IpAddr, Ipv4Addr},
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::{InMemoryFileSystem, ScriptedCommandRunner};

const STOCK_PF_CONF: &str =
    "scrub-anchor \"com.apple/*\"\nnat-anchor \"com.apple/*\"\nanchor \"com.apple/*\"\n";
const REGISTERED_PF_CONF: &str = "scrub-anchor \"com.apple/*\"\nnat-anchor \"com.apple/*\"\nanchor \"com.apple/*\"\nanchor \"byocvpn\"\n";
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
fn blocks_everything_but_loopback_address_setup_and_the_daemon_when_there_is_no_tunnel() {
    // When
    let rules = build_anchor_rules(None);

    // Then
    assert_eq!(rules, CLOSED_RULES);
}

#[test]
fn also_passes_the_wireguard_endpoint_and_the_interface_when_there_is_a_tunnel() {
    // Given
    let passage = TunnelPassage {
        server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        interface_name: "utun7".to_string(),
        local_addresses: Vec::new(),
    };

    // When
    let rules = build_anchor_rules(Some(&passage));

    // Then
    assert_eq!(
        rules,
        format!("{CLOSED_RULES}pass out proto udp to 203.0.113.10 port 51820\npass on utun7\n")
    );
}

#[test]
fn appends_the_anchor_directive_when_pf_conf_lacks_it() {
    // When
    let updated = with_anchor_directive(STOCK_PF_CONF);

    // Then
    assert_eq!(updated, Some(REGISTERED_PF_CONF.to_string()));
}

#[test]
fn leaves_pf_conf_alone_when_the_anchor_is_already_registered() {
    // When
    let updated = with_anchor_directive(REGISTERED_PF_CONF);

    // Then
    assert_eq!(updated, None);
}

#[test]
fn removes_only_the_anchor_directive_when_pf_conf_registers_it() {
    // When
    let updated = remove_anchor_directive(REGISTERED_PF_CONF);

    // Then
    assert_eq!(updated, Some(STOCK_PF_CONF.to_string()));
}

#[test]
fn leaves_pf_conf_alone_when_the_anchor_was_never_registered() {
    // When
    let updated = remove_anchor_directive(STOCK_PF_CONF);

    // Then
    assert_eq!(updated, None);
}

#[test]
fn is_an_anchor_line_when_it_names_the_anchor_exactly() {
    assert!(is_anchor_line("anchor \"byocvpn\""));
}

#[test]
fn is_an_anchor_line_when_it_is_indented_and_has_trailing_options() {
    assert!(is_anchor_line("  anchor \"byocvpn\" all"));
}

#[test]
fn is_not_an_anchor_line_when_another_anchor_name_starts_the_same() {
    assert!(!is_anchor_line("anchor \"byocvpn-other\""));
}

#[test]
fn is_not_an_anchor_line_when_it_names_another_anchor() {
    assert!(!is_anchor_line("anchor \"com.apple/*\""));
}

fn build_passage() -> TunnelPassage {
    TunnelPassage {
        server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        interface_name: "utun7".to_string(),
        local_addresses: Vec::new(),
    }
}

#[test]
fn writes_the_rules_registers_the_anchor_and_enables_pf_when_closing_around_a_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.apply_closed_rules(Some(&build_passage()))?;

    // Then
    assert_eq!(
        files.content_of("/tmp/byocvpn-killswitch.pf"),
        Some(format!(
            "{CLOSED_RULES}pass out proto udp to 203.0.113.10 port 51820\npass on utun7\n"
        ))
    );
    assert_eq!(
        files.content_of("/etc/pf.conf"),
        Some(REGISTERED_PF_CONF.to_string())
    );
    assert_eq!(
        runner.commands_run(),
        [
            "pfctl -f /etc/pf.conf",
            "pfctl -a byocvpn -f /tmp/byocvpn-killswitch.pf",
            "pfctl -e",
        ]
    );
    Ok(())
}

#[test]
fn writes_the_rules_with_no_passage_when_closing_without_a_tunnel()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.apply_closed_rules(None)?;

    // Then
    assert_eq!(
        files.content_of("/tmp/byocvpn-killswitch.pf"),
        Some(CLOSED_RULES.to_string())
    );
    Ok(())
}

#[test]
fn skips_the_pf_conf_reload_when_the_anchor_is_already_registered()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", REGISTERED_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.apply_closed_rules(None)?;

    // Then
    assert_eq!(
        files.content_of("/etc/pf.conf"),
        Some(REGISTERED_PF_CONF.to_string())
    );
    assert_eq!(
        runner.commands_run(),
        ["pfctl -a byocvpn -f /tmp/byocvpn-killswitch.pf", "pfctl -e"]
    );
    Ok(())
}

#[test]
fn closes_the_firewall_when_pf_is_already_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new().with_rejection("pfctl -e", "pf already enabled");
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.apply_closed_rules(None)?;

    // Then
    assert_eq!(
        files.content_of("/tmp/byocvpn-killswitch.pf"),
        Some(CLOSED_RULES.to_string())
    );
    Ok(())
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the exit status text differs on Windows, where no firewall command is run"
)]
fn fails_to_close_when_pfctl_rejects_the_anchor() {
    // Given
    let runner = ScriptedCommandRunner::new().with_rejection(
        "pfctl -a byocvpn -f /tmp/byocvpn-killswitch.pf",
        "syntax error",
    );
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    let message = firewall
        .apply_closed_rules(Some(&build_passage()))
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command pfctl exited with exit status: 1: syntax error"
    );
}

#[test]
fn fails_to_close_when_pf_conf_cannot_be_read() {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new();
    let firewall = PfFirewall::new(&runner, &files);

    // When
    let message = firewall
        .apply_closed_rules(None)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("/etc/pf.conf"), "{message}");
    assert_eq!(runner.commands_run().len(), 0);
}

#[test]
fn flushes_the_anchor_and_restores_pf_conf_when_opening() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new()
        .with_file("/etc/pf.conf", REGISTERED_PF_CONF)
        .with_file("/tmp/byocvpn-killswitch.pf", CLOSED_RULES);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.remove_rules()?;

    // Then
    assert_eq!(
        files.content_of("/etc/pf.conf"),
        Some(STOCK_PF_CONF.to_string())
    );
    assert_eq!(files.content_of("/tmp/byocvpn-killswitch.pf"), None);
    assert_eq!(
        runner.commands_run(),
        ["pfctl -a byocvpn -F all", "pfctl -f /etc/pf.conf"]
    );
    Ok(())
}

#[test]
fn leaves_pf_conf_alone_when_opening_a_firewall_that_was_never_closed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.remove_rules()?;

    // Then
    assert_eq!(
        files.content_of("/etc/pf.conf"),
        Some(STOCK_PF_CONF.to_string())
    );
    assert_eq!(runner.commands_run(), ["pfctl -a byocvpn -F all"]);
    Ok(())
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the exit status text differs on Windows, where no firewall command is run"
)]
fn fails_to_open_and_keeps_pf_conf_when_pfctl_cannot_flush_the_anchor() {
    // Given
    let runner =
        ScriptedCommandRunner::new().with_rejection("pfctl -a byocvpn -F all", "pf is busy");
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", REGISTERED_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    let message = firewall
        .remove_rules()
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "kill switch command pfctl exited with exit status: 1: pf is busy"
    );
    assert_eq!(
        files.content_of("/etc/pf.conf"),
        Some(REGISTERED_PF_CONF.to_string())
    );
}

#[test]
fn pf_conf_keeps_its_own_permissions_when_closing() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let runner = ScriptedCommandRunner::new();
    let files = InMemoryFileSystem::new().with_file("/etc/pf.conf", STOCK_PF_CONF);
    let firewall = PfFirewall::new(&runner, &files);

    // When
    firewall.apply_closed_rules(Some(&build_passage()))?;

    // Then
    assert!(!files.is_private("/etc/pf.conf"));
    Ok(())
}
