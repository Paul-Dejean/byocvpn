use std::io::ErrorKind;

use byocvpn_core::{
    error::{Result, TunnelError},
    managed_resources::WIREGUARD_PORT,
};
use tracing::{debug, info};

use super::{Firewall, TunnelPassage};
use crate::system::{
    command::{CommandRunner, build_arguments},
    files::FileSystem,
};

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

#[derive(Debug)]
pub struct PfFirewall<R, F> {
    runner: R,
    files: F,
}

impl<R: CommandRunner, F: FileSystem> PfFirewall<R, F> {
    pub const fn new(runner: R, files: F) -> Self {
        Self { runner, files }
    }

    fn write_anchor_file(&self, anchor_rules: &str) -> Result<()> {
        self.files
            .write(ANCHOR_FILE, anchor_rules)
            .map_err(|source| {
                TunnelError::KillSwitchFile {
                    operation: "write",
                    path: ANCHOR_FILE,
                    source,
                }
                .into()
            })
    }

    fn ensure_anchor_in_pf_conf(&self) -> Result<()> {
        let content = self.read_pf_conf()?;
        let Some(updated) = with_anchor_directive(&content) else {
            return Ok(());
        };
        self.write_pf_conf(&updated)?;
        self.run_pfctl(&["-f", PF_CONF])
    }

    fn remove_anchor_from_pf_conf(&self) -> Result<()> {
        let content = self.read_pf_conf()?;
        let Some(updated) = without_anchor_directive(&content) else {
            return Ok(());
        };
        self.write_pf_conf(&updated)?;
        self.run_pfctl(&["-f", PF_CONF])
    }

    fn enable_pf(&self) -> Result<()> {
        let output = self
            .runner
            .run(PFCTL_COMMAND, &build_arguments(&["-e"]))
            .map_err(|source| TunnelError::KillSwitchCommand {
                command: PFCTL_COMMAND,
                source,
            })?;
        if !output.is_success() {
            debug!(status = %output.status, "pfctl -e did not succeed, pf is already enabled");
        }
        Ok(())
    }

    fn run_pfctl(&self, arguments: &[&str]) -> Result<()> {
        let output = self
            .runner
            .run(PFCTL_COMMAND, &build_arguments(arguments))
            .map_err(|source| TunnelError::KillSwitchCommand {
                command: PFCTL_COMMAND,
                source,
            })?;
        if !output.is_success() {
            return Err(TunnelError::KillSwitchCommandRejected {
                command: PFCTL_COMMAND,
                status: output.status,
                stderr: output.stderr.trim().to_string(),
            }
            .into());
        }
        Ok(())
    }

    fn read_pf_conf(&self) -> Result<String> {
        self.files.read_to_string(PF_CONF).map_err(|source| {
            TunnelError::KillSwitchFile {
                operation: "read",
                path: PF_CONF,
                source,
            }
            .into()
        })
    }

    fn write_pf_conf(&self, content: &str) -> Result<()> {
        self.files.write(PF_CONF, content).map_err(|source| {
            TunnelError::KillSwitchFile {
                operation: "write",
                path: PF_CONF,
                source,
            }
            .into()
        })
    }
}

impl<R: CommandRunner, F: FileSystem> Firewall for PfFirewall<R, F> {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()> {
        self.write_anchor_file(&build_anchor_rules(passage))?;
        self.ensure_anchor_in_pf_conf()?;
        self.run_pfctl(&["-a", ANCHOR_NAME, "-f", ANCHOR_FILE])?;
        self.enable_pf()?;
        info!(has_tunnel = passage.is_some(), "kill switch applied");
        Ok(())
    }

    fn remove_rules(&self) -> Result<()> {
        self.run_pfctl(&["-a", ANCHOR_NAME, "-F", "all"])?;
        self.remove_anchor_from_pf_conf()?;
        if let Err(error) = self.files.remove_file(ANCHOR_FILE)
            && error.kind() != ErrorKind::NotFound
        {
            debug!(%error, path = ANCHOR_FILE, "anchor file was not removed");
        }
        info!("kill switch removed");
        Ok(())
    }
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

pub fn with_anchor_directive(pf_conf: &str) -> Option<String> {
    if pf_conf.lines().any(is_anchor_line) {
        return None;
    }
    Some(format!("{}\n{ANCHOR_DIRECTIVE}\n", pf_conf.trim_end()))
}

pub fn without_anchor_directive(pf_conf: &str) -> Option<String> {
    if !pf_conf.lines().any(is_anchor_line) {
        return None;
    }
    let kept_lines: Vec<&str> = pf_conf
        .lines()
        .filter(|line| !is_anchor_line(line))
        .collect();
    Some(format!("{}\n", kept_lines.join("\n")))
}

fn is_anchor_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed == ANCHOR_DIRECTIVE || trimmed.starts_with(&format!("{ANCHOR_DIRECTIVE} "))
}

#[cfg(test)]
mod tests {
    use std::{
        error::Error as StdError,
        net::{IpAddr, Ipv4Addr},
        result::Result as StdResult,
    };

    use mockall::Sequence;

    use super::*;
    use crate::system::{
        command::MockCommandRunner,
        test_support::{InMemoryFileSystem, expect_command, failed_output, successful_output},
    };

    const STOCK_PF_CONF: &str =
        "scrub-anchor \"com.apple/*\"\nnat-anchor \"com.apple/*\"\nanchor \"com.apple/*\"\n";
    const RELOAD_PF_CONF: &[&str] = &["-f", "/etc/pf.conf"];
    const LOAD_ANCHOR: &[&str] = &["-a", "byocvpn", "-f", "/tmp/byocvpn-killswitch.pf"];
    const ENABLE_PF: &[&str] = &["-e"];
    const FLUSH_ANCHOR: &[&str] = &["-a", "byocvpn", "-F", "all"];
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

    fn sample_passage() -> TunnelPassage {
        TunnelPassage {
            server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
            interface_name: "utun7".to_string(),
            local_addresses: Vec::new(),
        }
    }

    #[test]
    fn rules_without_a_tunnel_block_everything_but_loopback_address_setup_and_the_daemon() {
        assert_eq!(build_anchor_rules(None), CLOSED_RULES);
    }

    #[test]
    fn rules_with_a_tunnel_also_pass_the_wireguard_endpoint_and_the_interface() {
        assert_eq!(
            build_anchor_rules(Some(&sample_passage())),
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

    #[test]
    fn anchor_directive_is_appended_once() -> StdResult<(), Box<dyn StdError>> {
        let with_directive = with_anchor_directive(STOCK_PF_CONF).ok_or("directive not added")?;

        assert!(with_directive.ends_with("anchor \"com.apple/*\"\nanchor \"byocvpn\"\n"));
        assert_eq!(with_anchor_directive(&with_directive), None);
        Ok(())
    }

    #[test]
    fn anchor_directive_is_removed_without_touching_other_lines() -> StdResult<(), Box<dyn StdError>>
    {
        let with_directive = with_anchor_directive(STOCK_PF_CONF).ok_or("directive not added")?;

        let restored = without_anchor_directive(&with_directive).ok_or("directive not removed")?;

        assert_eq!(restored, STOCK_PF_CONF);
        assert_eq!(without_anchor_directive(STOCK_PF_CONF), None);
        Ok(())
    }

    #[test]
    fn closing_writes_the_rules_registers_the_anchor_and_enables_pf()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            RELOAD_PF_CONF,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            LOAD_ANCHOR,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            ENABLE_PF,
            successful_output(""),
        );
        let files = InMemoryFileSystem::new().with_file(PF_CONF, STOCK_PF_CONF);
        let firewall = PfFirewall::new(runner, &files);

        firewall.apply_closed_rules(Some(&sample_passage()))?;

        assert_eq!(
            files.content_of(ANCHOR_FILE),
            Some(build_anchor_rules(Some(&sample_passage())))
        );
        assert_eq!(
            files.content_of(PF_CONF),
            with_anchor_directive(STOCK_PF_CONF)
        );
        Ok(())
    }

    #[test]
    fn closing_without_a_tunnel_writes_the_rules_with_no_passage()
    -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            LOAD_ANCHOR,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            ENABLE_PF,
            successful_output(""),
        );
        let registered = with_anchor_directive(STOCK_PF_CONF).ok_or("directive not added")?;
        let files = InMemoryFileSystem::new().with_file(PF_CONF, &registered);
        let firewall = PfFirewall::new(runner, &files);

        firewall.apply_closed_rules(None)?;

        assert_eq!(
            files.content_of(ANCHOR_FILE),
            Some(CLOSED_RULES.to_string())
        );
        assert_eq!(files.content_of(PF_CONF), Some(registered));
        Ok(())
    }

    #[test]
    fn closing_tolerates_pf_being_enabled_already() -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            RELOAD_PF_CONF,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            LOAD_ANCHOR,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            ENABLE_PF,
            failed_output("pf already enabled"),
        );
        let files = InMemoryFileSystem::new().with_file(PF_CONF, STOCK_PF_CONF);
        let firewall = PfFirewall::new(runner, &files);

        firewall.apply_closed_rules(None)?;
        Ok(())
    }

    #[test]
    fn closing_fails_when_pfctl_rejects_the_anchor() {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            RELOAD_PF_CONF,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            LOAD_ANCHOR,
            failed_output("syntax error"),
        );
        let files = InMemoryFileSystem::new().with_file(PF_CONF, STOCK_PF_CONF);
        let firewall = PfFirewall::new(runner, &files);

        let message = firewall
            .apply_closed_rules(Some(&sample_passage()))
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("syntax error"), "{message}");
    }

    #[test]
    fn opening_flushes_the_anchor_and_restores_pf_conf() -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            FLUSH_ANCHOR,
            successful_output(""),
        );
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            RELOAD_PF_CONF,
            successful_output(""),
        );
        let registered = with_anchor_directive(STOCK_PF_CONF).ok_or("directive not added")?;
        let files = InMemoryFileSystem::new()
            .with_file(PF_CONF, &registered)
            .with_file(ANCHOR_FILE, CLOSED_RULES);
        let firewall = PfFirewall::new(runner, &files);

        firewall.remove_rules()?;

        assert_eq!(files.content_of(PF_CONF), Some(STOCK_PF_CONF.to_string()));
        assert_eq!(files.content_of(ANCHOR_FILE), None);
        Ok(())
    }

    #[test]
    fn opening_is_idempotent_when_nothing_was_applied() -> StdResult<(), Box<dyn StdError>> {
        let mut runner = MockCommandRunner::new();
        let mut sequence = Sequence::new();
        expect_command(
            &mut runner,
            &mut sequence,
            "pfctl",
            FLUSH_ANCHOR,
            successful_output(""),
        );
        let files = InMemoryFileSystem::new().with_file(PF_CONF, STOCK_PF_CONF);
        let firewall = PfFirewall::new(runner, &files);

        firewall.remove_rules()?;

        assert_eq!(files.content_of(PF_CONF), Some(STOCK_PF_CONF.to_string()));
        Ok(())
    }
}
