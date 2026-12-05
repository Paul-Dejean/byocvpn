use std::net::{Ipv4Addr, Ipv6Addr};

use pretty_assertions::assert_eq;

use super::*;

fn build_passage() -> TunnelPassage {
    TunnelPassage {
        server_ip: IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        interface_name: "ByocVPN".to_string(),
        local_addresses: vec![
            IpAddr::V4(Ipv4Addr::new(10, 66, 66, 2)),
            IpAddr::V6(Ipv6Addr::new(0xfd42, 0x42, 0x42, 0, 0, 0, 0, 2)),
        ],
    }
}

fn select_layer(
    specifications: &[FilterSpecification],
    family: FilterFamily,
    direction: FilterDirection,
) -> Vec<(FilterAction, Vec<FilterCondition>)> {
    specifications
        .iter()
        .filter(|specification| {
            specification.family == family && specification.direction == direction
        })
        .map(|specification| (specification.action, specification.conditions.clone()))
        .collect()
}

#[test]
fn permits_loopback_the_daemon_and_dhcp_then_blocks_when_outbound_ipv4_has_no_tunnel() {
    // When
    let specifications = build_filter_specifications(None);

    // Then
    assert_eq!(
        select_layer(&specifications, FilterFamily::V4, FilterDirection::Outbound),
        [
            (FilterAction::Permit, vec![FilterCondition::Loopback]),
            (
                FilterAction::Permit,
                vec![FilterCondition::DaemonApplication]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(17),
                    FilterCondition::LocalPort(68),
                    FilterCondition::RemotePort(67),
                ]
            ),
            (FilterAction::Block, Vec::new()),
        ]
    );
}

#[test]
fn permits_dhcpv6_and_neighbour_discovery_but_not_the_daemon_when_inbound_ipv6_has_no_tunnel() {
    // When
    let specifications = build_filter_specifications(None);

    // Then
    assert_eq!(
        select_layer(&specifications, FilterFamily::V6, FilterDirection::Inbound),
        [
            (FilterAction::Permit, vec![FilterCondition::Loopback]),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(17),
                    FilterCondition::LocalPort(546),
                    FilterCondition::RemotePort(547),
                ]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(58),
                    FilterCondition::LocalPort(134)
                ]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(58),
                    FilterCondition::LocalPort(135)
                ]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(58),
                    FilterCondition::LocalPort(136)
                ]
            ),
            (FilterAction::Block, Vec::new()),
        ]
    );
}

#[test]
fn permits_the_tunnel_address_and_the_endpoint_when_outbound_ipv4_has_a_tunnel() {
    // When
    let specifications = build_filter_specifications(Some(&build_passage()));

    // Then
    assert_eq!(
        select_layer(&specifications, FilterFamily::V4, FilterDirection::Outbound),
        [
            (FilterAction::Permit, vec![FilterCondition::Loopback]),
            (
                FilterAction::Permit,
                vec![FilterCondition::DaemonApplication]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(17),
                    FilterCondition::LocalPort(68),
                    FilterCondition::RemotePort(67),
                ]
            ),
            (
                FilterAction::Permit,
                vec![FilterCondition::LocalAddress(IpAddr::V4(Ipv4Addr::new(
                    10, 66, 66, 2
                )))]
            ),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::RemoteAddress(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10))),
                    FilterCondition::Protocol(17),
                    FilterCondition::RemotePort(51820),
                ]
            ),
            (FilterAction::Block, Vec::new()),
        ]
    );
}

#[test]
fn permits_the_tunnel_address_but_not_the_endpoint_when_inbound_ipv4_has_a_tunnel() {
    // When
    let specifications = build_filter_specifications(Some(&build_passage()));

    // Then
    assert_eq!(
        select_layer(&specifications, FilterFamily::V4, FilterDirection::Inbound),
        [
            (FilterAction::Permit, vec![FilterCondition::Loopback]),
            (
                FilterAction::Permit,
                vec![
                    FilterCondition::Protocol(17),
                    FilterCondition::LocalPort(68),
                    FilterCondition::RemotePort(67),
                ]
            ),
            (
                FilterAction::Permit,
                vec![FilterCondition::LocalAddress(IpAddr::V4(Ipv4Addr::new(
                    10, 66, 66, 2
                )))]
            ),
            (FilterAction::Block, Vec::new()),
        ]
    );
}

#[test]
fn block_filter_weighs_less_than_any_permit_filter() {
    // When
    let specifications = build_filter_specifications(Some(&build_passage()));

    // Then
    let weights: Vec<(FilterAction, u8)> = specifications
        .iter()
        .filter(|specification| {
            specification.family == FilterFamily::V4
                && specification.direction == FilterDirection::Inbound
        })
        .map(|specification| (specification.action, specification.weight()))
        .collect();
    assert_eq!(
        weights,
        [
            (FilterAction::Permit, 15),
            (FilterAction::Permit, 15),
            (FilterAction::Permit, 15),
            (FilterAction::Block, 0),
        ]
    );
}
