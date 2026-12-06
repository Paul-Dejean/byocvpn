use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::InMemoryRouteTable;

#[test]
fn covers_only_the_server_address_when_it_is_ipv4() {
    // When
    let route = build_server_host_route(
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)),
    );

    // Then
    assert_eq!(
        route,
        RouteEntry::new(
            IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(203, 0, 113, 10), 32)),
            RouteTarget::Gateway(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)))
        )
    );
}

#[test]
fn covers_only_the_server_address_when_it_is_ipv6() {
    // When
    let route = build_server_host_route(
        IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0x10)),
        IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)),
    );

    // Then
    assert_eq!(route.destination.to_string(), "2001:db8::10/128");
}

#[test]
fn tunnel_routes_split_each_default_route_in_two_halves() {
    // When
    let routes = build_tunnel_routes(12);

    // Then
    assert_eq!(
        routes,
        [
            RouteEntry::new(
                IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::UNSPECIFIED, 1)),
                RouteTarget::Interface(12)
            ),
            RouteEntry::new(
                IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(128, 0, 0, 0), 1)),
                RouteTarget::Interface(12)
            ),
            RouteEntry::new(
                IpNet::V6(Ipv6Net::new_assert(Ipv6Addr::UNSPECIFIED, 1)),
                RouteTarget::Interface(12)
            ),
            RouteEntry::new(
                IpNet::V6(Ipv6Net::new_assert(
                    Ipv6Addr::new(0x8000, 0, 0, 0, 0, 0, 0, 0),
                    1
                )),
                RouteTarget::Interface(12)
            ),
        ]
    );
}

#[test]
fn route_exists_when_the_error_is_already_exists() {
    assert!(is_existing_route_error(&IoError::from(
        ErrorKind::AlreadyExists
    )));
}

#[test]
fn route_exists_when_netlink_reports_file_exists() {
    assert!(is_existing_route_error(&IoError::other(
        "Received a netlink error message File exists (os error 17)"
    )));
}

#[test]
fn route_does_not_exist_when_permission_is_denied() {
    assert!(!is_existing_route_error(&IoError::from(
        ErrorKind::PermissionDenied
    )));
}

#[test]
fn route_is_missing_when_the_error_is_not_found() {
    assert!(is_missing_route_error(&IoError::from(ErrorKind::NotFound)));
}

#[test]
fn route_is_missing_when_the_os_reports_no_such_process() {
    assert!(is_missing_route_error(&IoError::from_raw_os_error(3)));
}

#[test]
fn route_is_not_missing_when_permission_is_denied() {
    assert!(!is_missing_route_error(&IoError::from(
        ErrorKind::PermissionDenied
    )));
}

const GATEWAY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
const NEW_GATEWAY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 254));

fn build_host_route(gateway: IpAddr) -> RouteEntry {
    RouteEntry::new(
        IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(203, 0, 113, 10), 32)),
        RouteTarget::Gateway(gateway),
    )
}

#[tokio::test]
async fn installs_the_host_route_and_both_halves_of_each_default_route_when_adding()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let table = InMemoryRouteTable::new().with_default_gateway(GATEWAY);

    // When
    add_vpn_routes(&table, 12, "203.0.113.10").await?;

    // Then
    assert_eq!(
        table.routes(),
        [
            "203.0.113.10/32 via Gateway(192.0.2.1)",
            "0.0.0.0/1 via Interface(12)",
            "128.0.0.0/1 via Interface(12)",
            "::/1 via Interface(12)",
            "8000::/1 via Interface(12)",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_one_copy_of_each_route_when_adding_twice() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let table = InMemoryRouteTable::new().with_default_gateway(GATEWAY);
    add_vpn_routes(&table, 12, "203.0.113.10").await?;

    // When
    add_vpn_routes(&table, 12, "203.0.113.10").await?;

    // Then
    assert_eq!(
        table.routes(),
        [
            "203.0.113.10/32 via Gateway(192.0.2.1)",
            "0.0.0.0/1 via Interface(12)",
            "128.0.0.0/1 via Interface(12)",
            "::/1 via Interface(12)",
            "8000::/1 via Interface(12)",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn fails_and_installs_nothing_when_there_is_no_default_gateway() {
    // Given
    let table = InMemoryRouteTable::new();

    // When
    let message = add_vpn_routes(&table, 12, "203.0.113.10")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "no default gateway found");
    assert_eq!(table.routes().len(), 0);
}

#[tokio::test]
async fn fails_and_removes_the_routes_already_added_when_a_tunnel_route_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let table = InMemoryRouteTable::new()
        .with_default_gateway(GATEWAY)
        .rejecting_destination("::/1".parse()?);

    // When
    let message = add_vpn_routes(&table, 12, "203.0.113.10")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "route addition failed");
    assert_eq!(table.routes().len(), 0);
    Ok(())
}

#[tokio::test]
async fn fails_and_installs_nothing_when_the_server_address_is_unparsable() {
    // Given
    let table = InMemoryRouteTable::new().with_default_gateway(GATEWAY);

    // When
    let message = add_vpn_routes(&table, 12, "not-an-address")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert!(message.contains("not-an-address"), "{message}");
    assert_eq!(table.routes().len(), 0);
}

#[tokio::test]
async fn deletes_every_installed_route_when_removing() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let table = InMemoryRouteTable::new().with_default_gateway(GATEWAY);
    add_vpn_routes(&table, 12, "203.0.113.10").await?;

    // When
    remove_vpn_routes(&table, 12, "203.0.113.10").await;

    // Then
    assert_eq!(table.routes().len(), 0);
    Ok(())
}

#[tokio::test]
async fn keeps_unrelated_routes_when_removing_routes_that_were_never_installed() {
    // Given
    let table = InMemoryRouteTable::new()
        .with_default_gateway(GATEWAY)
        .with_route(RouteEntry::new(
            IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(10, 0, 0, 0), 8)),
            RouteTarget::Interface(4),
        ));

    // When
    remove_vpn_routes(&table, 12, "203.0.113.10").await;

    // Then
    assert_eq!(table.routes(), ["10.0.0.0/8 via Interface(4)"]);
}

#[tokio::test]
async fn moves_the_host_route_to_the_new_gateway_when_the_gateway_changes() {
    // Given
    let table = InMemoryRouteTable::new()
        .with_default_gateway(NEW_GATEWAY)
        .with_route(build_host_route(GATEWAY));
    let mut last_gateway = Some(GATEWAY);

    // When
    update_server_host_route(&table, "203.0.113.10", &mut last_gateway).await;

    // Then
    assert_eq!(last_gateway, Some(NEW_GATEWAY));
    assert_eq!(table.routes(), ["203.0.113.10/32 via Gateway(192.0.2.254)"]);
}

#[tokio::test]
async fn touches_no_route_when_the_gateway_is_unchanged() {
    // Given
    let table = InMemoryRouteTable::new()
        .with_default_gateway(GATEWAY)
        .with_route(build_host_route(GATEWAY));
    let mut last_gateway = Some(GATEWAY);

    // When
    update_server_host_route(&table, "203.0.113.10", &mut last_gateway).await;

    // Then
    assert_eq!(last_gateway, Some(GATEWAY));
    assert_eq!(table.routes(), ["203.0.113.10/32 via Gateway(192.0.2.1)"]);
}

#[tokio::test]
async fn deletes_the_host_route_when_the_gateway_is_lost() {
    // Given
    let table = InMemoryRouteTable::new().with_route(build_host_route(GATEWAY));
    let mut last_gateway = Some(GATEWAY);

    // When
    update_server_host_route(&table, "203.0.113.10", &mut last_gateway).await;

    // Then
    assert_eq!(last_gateway, None);
    assert_eq!(table.routes().len(), 0);
}

#[tokio::test]
async fn adds_the_host_route_back_when_a_gateway_returns() {
    // Given
    let table = InMemoryRouteTable::new().with_default_gateway(NEW_GATEWAY);
    let mut last_gateway = None;

    // When
    update_server_host_route(&table, "203.0.113.10", &mut last_gateway).await;

    // Then
    assert_eq!(last_gateway, Some(NEW_GATEWAY));
    assert_eq!(table.routes(), ["203.0.113.10/32 via Gateway(192.0.2.254)"]);
}
