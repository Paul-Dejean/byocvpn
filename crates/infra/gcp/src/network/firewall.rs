use byocvpn_core::managed_resources::{ANY_IPV4_CIDR, ANY_IPV6_CIDR, WIREGUARD_PORT};
use google_cloud_compute_v1::model::{
    Firewall,
    firewall::{Allowed, Direction},
};
use tracing::info;

use crate::{
    client::GcpClient,
    error::{LabelOperation, Result},
    network::vpc::build_vpc_link,
    operations::await_compute_operation,
};

const FIREWALL_PRIORITY: i32 = 1000;

struct FirewallRuleSpec {
    name_suffix: &'static str,
    source_range: &'static str,
    description: &'static str,
}

const FIREWALL_RULES: [FirewallRuleSpec; 2] = [
    FirewallRuleSpec {
        name_suffix: "wireguard-ipv4",
        source_range: ANY_IPV4_CIDR,
        description: "Allow WireGuard UDP and health TCP on 51820 (IPv4) for byocvpn",
    },
    FirewallRuleSpec {
        name_suffix: "wireguard-ipv6",
        source_range: ANY_IPV6_CIDR,
        description: "Allow WireGuard UDP and health TCP on 51820 (IPv6) for byocvpn",
    },
];

pub async fn ensure_firewall_rules(client: &GcpClient) -> Result<()> {
    for rule in &FIREWALL_RULES {
        let rule_name = client.namespace.build_resource_name(rule.name_suffix);
        match get_firewall_rule(client, &rule_name).await? {
            Some(existing_rule) if matches_desired_rule(client, &existing_rule, rule) => {}
            Some(_) => {
                info!(rule = %rule_name, "firewall rule drifted, patching");
                patch_firewall_rule(client, &rule_name, rule).await?;
            }
            None => create_firewall_rule(client, &rule_name, rule).await?,
        }
    }
    Ok(())
}

async fn get_firewall_rule(client: &GcpClient, name: &str) -> Result<Option<Firewall>> {
    let lookup = client
        .firewalls
        .get()
        .set_project(&client.project_id)
        .set_firewall(name)
        .send()
        .await
        .label_operation("compute.firewalls.get");
    match lookup {
        Ok(rule) => Ok(Some(rule)),
        Err(error) if error.is_not_found() => Ok(None),
        Err(error) => Err(error),
    }
}

fn matches_desired_rule(
    client: &GcpClient,
    existing_rule: &Firewall,
    rule: &FirewallRuleSpec,
) -> bool {
    existing_rule.allowed == build_desired_allowed()
        && existing_rule.source_ranges == [rule.source_range.to_string()]
        && existing_rule.target_tags == [client.namespace.as_str().to_string()]
}

async fn patch_firewall_rule(
    client: &GcpClient,
    rule_name: &str,
    rule: &FirewallRuleSpec,
) -> Result<()> {
    let patch_body = Firewall::new()
        .set_allowed(build_desired_allowed())
        .set_source_ranges([rule.source_range])
        .set_target_tags([client.namespace.as_str()])
        .set_direction(Direction::Ingress)
        .set_priority(FIREWALL_PRIORITY);
    let patch = client
        .firewalls
        .patch()
        .set_project(&client.project_id)
        .set_firewall(rule_name)
        .set_body(patch_body)
        .poller();
    await_compute_operation("compute.firewalls.update", patch).await?;
    info!(rule = %rule_name, "firewall rule patched");
    Ok(())
}

async fn create_firewall_rule(
    client: &GcpClient,
    rule_name: &str,
    rule: &FirewallRuleSpec,
) -> Result<()> {
    let firewall = Firewall::new()
        .set_name(rule_name)
        .set_network(build_vpc_link(client))
        .set_description(rule.description)
        .set_direction(Direction::Ingress)
        .set_priority(FIREWALL_PRIORITY)
        .set_target_tags([client.namespace.as_str()])
        .set_allowed(build_desired_allowed())
        .set_source_ranges([rule.source_range]);
    let insert = client
        .firewalls
        .insert()
        .set_project(&client.project_id)
        .set_body(firewall)
        .poller();
    await_compute_operation("compute.firewalls.create", insert).await?;
    info!(rule = %rule_name, "firewall rule created");
    Ok(())
}

fn build_desired_allowed() -> Vec<Allowed> {
    ["udp", "tcp"]
        .into_iter()
        .map(|protocol| {
            Allowed::new()
                .set_ip_protocol(protocol)
                .set_ports([WIREGUARD_PORT.to_string()])
        })
        .collect()
}
