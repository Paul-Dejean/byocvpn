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
mod tests;
