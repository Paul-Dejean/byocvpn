use std::net::IpAddr;

use byocvpn_core::managed_resources::WIREGUARD_PORT;

use super::TunnelPassage;

const UDP_PROTOCOL: u8 = 17;
const ICMPV6_PROTOCOL: u8 = 58;
const PERMIT_WEIGHT: u8 = 15;
const BLOCK_WEIGHT: u8 = 0;
const DHCP_CLIENT_PORT: u16 = 68;
const DHCP_SERVER_PORT: u16 = 67;
const DHCPV6_CLIENT_PORT: u16 = 546;
const DHCPV6_SERVER_PORT: u16 = 547;
const ROUTER_SOLICITATION: u16 = 133;
const ROUTER_ADVERTISEMENT: u16 = 134;
const NEIGHBOUR_SOLICITATION: u16 = 135;
const NEIGHBOUR_ADVERTISEMENT: u16 = 136;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterFamily {
    V4,
    V6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterDirection {
    Outbound,
    Inbound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterAction {
    Permit,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterCondition {
    Loopback,
    DaemonApplication,
    LocalAddress(IpAddr),
    RemoteAddress(IpAddr),
    Protocol(u8),
    LocalPort(u16),
    RemotePort(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterSpecification {
    pub name: &'static str,
    pub family: FilterFamily,
    pub direction: FilterDirection,
    pub action: FilterAction,
    pub conditions: Vec<FilterCondition>,
}

impl FilterFamily {
    const fn matches(self, address: IpAddr) -> bool {
        matches!(
            (self, address),
            (Self::V4, IpAddr::V4(_)) | (Self::V6, IpAddr::V6(_))
        )
    }
}

impl FilterSpecification {
    pub const fn weight(&self) -> u8 {
        match self.action {
            FilterAction::Permit => PERMIT_WEIGHT,
            FilterAction::Block => BLOCK_WEIGHT,
        }
    }
}

pub fn build_filter_specifications(passage: Option<&TunnelPassage>) -> Vec<FilterSpecification> {
    [FilterFamily::V4, FilterFamily::V6]
        .into_iter()
        .flat_map(|family| {
            [FilterDirection::Outbound, FilterDirection::Inbound]
                .into_iter()
                .flat_map(move |direction| build_layer_specifications(family, direction, passage))
        })
        .collect()
}

fn build_layer_specifications(
    family: FilterFamily,
    direction: FilterDirection,
    passage: Option<&TunnelPassage>,
) -> Vec<FilterSpecification> {
    let mut specifications = vec![build_permit(
        "ByocVPN permit loopback",
        family,
        direction,
        vec![FilterCondition::Loopback],
    )];
    if direction == FilterDirection::Outbound {
        specifications.push(build_permit(
            "ByocVPN permit the daemon",
            family,
            direction,
            vec![FilterCondition::DaemonApplication],
        ));
    }
    specifications.push(build_permit(
        "ByocVPN permit address configuration",
        family,
        direction,
        build_address_configuration_conditions(family),
    ));
    if family == FilterFamily::V6 {
        specifications.extend(build_neighbour_discovery_specifications(direction));
    }
    if let Some(passage) = passage {
        specifications.extend(build_passage_specifications(family, direction, passage));
    }
    specifications.push(FilterSpecification {
        name: "ByocVPN block everything else",
        family,
        direction,
        action: FilterAction::Block,
        conditions: Vec::new(),
    });
    specifications
}

fn build_neighbour_discovery_specifications(
    direction: FilterDirection,
) -> Vec<FilterSpecification> {
    select_neighbour_discovery_types(direction)
        .into_iter()
        .map(|message_type| {
            build_permit(
                "ByocVPN permit neighbour discovery",
                FilterFamily::V6,
                direction,
                vec![
                    FilterCondition::Protocol(ICMPV6_PROTOCOL),
                    FilterCondition::LocalPort(message_type),
                ],
            )
        })
        .collect()
}

fn build_passage_specifications(
    family: FilterFamily,
    direction: FilterDirection,
    passage: &TunnelPassage,
) -> Vec<FilterSpecification> {
    let mut specifications: Vec<FilterSpecification> = passage
        .local_addresses
        .iter()
        .filter(|address| family.matches(**address))
        .map(|address| {
            build_permit(
                "ByocVPN permit the tunnel",
                family,
                direction,
                vec![FilterCondition::LocalAddress(*address)],
            )
        })
        .collect();
    if direction == FilterDirection::Outbound && family.matches(passage.server_ip) {
        specifications.push(build_permit(
            "ByocVPN permit the WireGuard endpoint",
            family,
            direction,
            vec![
                FilterCondition::RemoteAddress(passage.server_ip),
                FilterCondition::Protocol(UDP_PROTOCOL),
                FilterCondition::RemotePort(WIREGUARD_PORT),
            ],
        ));
    }
    specifications
}

const fn build_permit(
    name: &'static str,
    family: FilterFamily,
    direction: FilterDirection,
    conditions: Vec<FilterCondition>,
) -> FilterSpecification {
    FilterSpecification {
        name,
        family,
        direction,
        action: FilterAction::Permit,
        conditions,
    }
}

fn build_address_configuration_conditions(family: FilterFamily) -> Vec<FilterCondition> {
    let (client_port, server_port) = match family {
        FilterFamily::V4 => (DHCP_CLIENT_PORT, DHCP_SERVER_PORT),
        FilterFamily::V6 => (DHCPV6_CLIENT_PORT, DHCPV6_SERVER_PORT),
    };
    vec![
        FilterCondition::Protocol(UDP_PROTOCOL),
        FilterCondition::LocalPort(client_port),
        FilterCondition::RemotePort(server_port),
    ]
}

const fn select_neighbour_discovery_types(direction: FilterDirection) -> [u16; 3] {
    match direction {
        FilterDirection::Outbound => [
            ROUTER_SOLICITATION,
            NEIGHBOUR_SOLICITATION,
            NEIGHBOUR_ADVERTISEMENT,
        ],
        FilterDirection::Inbound => [
            ROUTER_ADVERTISEMENT,
            NEIGHBOUR_SOLICITATION,
            NEIGHBOUR_ADVERTISEMENT,
        ],
    }
}

#[cfg(test)]
mod tests;
