use std::{
    io::{Error as IoError, ErrorKind},
    mem::replace,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use byocvpn_core::error::{Result, TunnelError};
use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use tracing::{debug, error, info, warn};

use super::route_table::{RouteEntry, RouteTable, RouteTarget};

const ROUTE_NOT_FOUND_OS_ERROR: i32 = 3;
const TUNNEL_DESTINATIONS: [IpNet; 4] = [
    IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::UNSPECIFIED, 1)),
    IpNet::V4(Ipv4Net::new_assert(Ipv4Addr::new(128, 0, 0, 0), 1)),
    IpNet::V6(Ipv6Net::new_assert(Ipv6Addr::UNSPECIFIED, 1)),
    IpNet::V6(Ipv6Net::new_assert(
        Ipv6Addr::new(0x8000, 0, 0, 0, 0, 0, 0, 0),
        1,
    )),
];

pub async fn add_vpn_routes<T: RouteTable>(
    table: &T,
    interface_index: u32,
    server_ip: &str,
) -> Result<()> {
    let server_address = parse_server_address(server_ip)?;

    if let Err(error) = add_server_host_route(table, server_address).await {
        warn!(%error, %server_ip, "server host route not added");
    }
    for route in build_tunnel_routes(interface_index) {
        if let Err(error) = add_route(table, &route).await {
            warn!(%error, ?route, "tunnel route not added");
        }
    }

    debug!(interface_index, "vpn routes added");
    Ok(())
}

pub async fn remove_vpn_routes<T: RouteTable>(table: &T, interface_index: u32, server_ip: &str) {
    match parse_server_address(server_ip) {
        Ok(server_address) => {
            if let Err(error) = delete_server_host_route(table, server_address).await {
                warn!(%error, %server_ip, "server host route not removed");
            }
        }
        Err(error) => warn!(%error, "server host route not removed"),
    }
    for route in build_tunnel_routes(interface_index) {
        if let Err(error) = delete_route(table, &route).await {
            warn!(%error, ?route, "tunnel route not removed");
        }
    }

    debug!(interface_index, "vpn routes removed");
}

pub async fn update_server_host_route<T: RouteTable>(
    table: &T,
    server_ip: &str,
    last_gateway: &mut Option<IpAddr>,
) {
    let current_gateway = table.default_gateway().await.ok().flatten();
    if current_gateway == *last_gateway {
        return;
    }

    info!(from = ?last_gateway, to = ?current_gateway, "default gateway changed");
    let previous_gateway = replace(last_gateway, current_gateway);

    let server_address = match parse_server_address(server_ip) {
        Ok(server_address) => server_address,
        Err(error) => {
            error!(%error, "host route not refreshed");
            return;
        }
    };

    if let Some(previous_gateway) = previous_gateway
        && let Err(error) = delete_route(
            table,
            &build_server_host_route(server_address, previous_gateway),
        )
        .await
    {
        warn!(%error, gateway = %previous_gateway, "old host route not deleted");
    }
    let Some(current_gateway) = current_gateway else {
        warn!("no default gateway, host route not re-added");
        return;
    };
    match add_route(
        table,
        &build_server_host_route(server_address, current_gateway),
    )
    .await
    {
        Ok(()) => debug!(%server_ip, gateway = %current_gateway, "host route refreshed"),
        Err(error) => error!(%error, gateway = %current_gateway, "host route not re-added"),
    }
}

pub fn build_server_host_route(server_address: IpAddr, gateway: IpAddr) -> RouteEntry {
    RouteEntry::new(IpNet::from(server_address), RouteTarget::Gateway(gateway))
}

pub fn build_tunnel_routes(interface_index: u32) -> Vec<RouteEntry> {
    TUNNEL_DESTINATIONS
        .into_iter()
        .map(|destination| RouteEntry::new(destination, RouteTarget::Interface(interface_index)))
        .collect()
}

async fn add_server_host_route<T: RouteTable>(table: &T, server_address: IpAddr) -> Result<()> {
    let gateway = resolve_default_gateway(table).await?;
    add_route(table, &build_server_host_route(server_address, gateway)).await
}

async fn delete_server_host_route<T: RouteTable>(table: &T, server_address: IpAddr) -> Result<()> {
    let gateway = resolve_default_gateway(table).await?;
    delete_route(table, &build_server_host_route(server_address, gateway)).await
}

async fn resolve_default_gateway<T: RouteTable>(table: &T) -> Result<IpAddr> {
    table
        .default_gateway()
        .await
        .map_err(TunnelError::route("default gateway lookup"))?
        .ok_or_else(|| TunnelError::NoDefaultGateway.into())
}

async fn add_route<T: RouteTable>(table: &T, route: &RouteEntry) -> Result<()> {
    match table.add(route).await {
        Ok(()) => {
            debug!(?route, "route added");
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            debug!(?route, "route already present");
            Ok(())
        }
        Err(source) => Err(TunnelError::route("addition")(source).into()),
    }
}

async fn delete_route<T: RouteTable>(table: &T, route: &RouteEntry) -> Result<()> {
    match table.delete(route).await {
        Ok(()) => {
            debug!(?route, "route deleted");
            Ok(())
        }
        Err(error) if is_missing_route_error(&error) => {
            debug!(?route, "route already absent");
            Ok(())
        }
        Err(source) => Err(TunnelError::route("deletion")(source).into()),
    }
}

pub fn is_missing_route_error(error: &IoError) -> bool {
    error.kind() == ErrorKind::NotFound || error.raw_os_error() == Some(ROUTE_NOT_FOUND_OS_ERROR)
}

fn parse_server_address(server_ip: &str) -> Result<IpAddr> {
    server_ip.parse().map_err(|source| {
        TunnelError::InvalidServerAddress {
            address: server_ip.to_string(),
            source,
        }
        .into()
    })
}

#[cfg(test)]
mod tests {
    use std::{error::Error as StdError, io::Result as IoResult, result::Result as StdResult};

    use mockall::{Sequence, predicate::eq};

    use super::*;
    use crate::routing::route_table::MockRouteTable;

    const INTERFACE_INDEX: u32 = 12;
    const SERVER_IP: &str = "203.0.113.10";
    const SERVER_ADDRESS: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));
    const SERVER_IPV6_ADDRESS: IpAddr =
        IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0x10));
    const GATEWAY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
    const NEW_GATEWAY: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 254));

    fn expect_gateway_lookup(
        table: &mut MockRouteTable,
        sequence: &mut Sequence,
        outcome: IoResult<Option<IpAddr>>,
    ) {
        table
            .expect_default_gateway()
            .times(1)
            .in_sequence(sequence)
            .return_once(move || outcome);
    }

    fn expect_add(
        table: &mut MockRouteTable,
        sequence: &mut Sequence,
        route: RouteEntry,
        outcome: IoResult<()>,
    ) {
        table
            .expect_add()
            .with(eq(route))
            .times(1)
            .in_sequence(sequence)
            .return_once(move |_| outcome);
    }

    fn expect_delete(
        table: &mut MockRouteTable,
        sequence: &mut Sequence,
        route: RouteEntry,
        outcome: IoResult<()>,
    ) {
        table
            .expect_delete()
            .with(eq(route))
            .times(1)
            .in_sequence(sequence)
            .return_once(move |_| outcome);
    }

    fn describe(routes: &[RouteEntry]) -> Vec<String> {
        routes
            .iter()
            .map(|route| format!("{} via {:?}", route.destination, route.target))
            .collect()
    }

    #[test]
    fn host_route_covers_exactly_the_server_address() {
        let ipv4_route = build_server_host_route(SERVER_ADDRESS, GATEWAY);
        let ipv6_route = build_server_host_route(SERVER_IPV6_ADDRESS, GATEWAY);

        assert_eq!(ipv4_route.destination.to_string(), "203.0.113.10/32");
        assert_eq!(ipv6_route.destination.to_string(), "2001:db8::10/128");
        assert_eq!(ipv4_route.target, RouteTarget::Gateway(GATEWAY));
    }

    #[test]
    fn tunnel_routes_split_each_default_route_in_two_halves() {
        assert_eq!(
            describe(&build_tunnel_routes(INTERFACE_INDEX)),
            [
                "0.0.0.0/1 via Interface(12)",
                "128.0.0.0/1 via Interface(12)",
                "::/1 via Interface(12)",
                "8000::/1 via Interface(12)",
            ]
        );
    }

    #[test]
    fn missing_route_errors_cover_not_found_and_esrch() {
        assert!(is_missing_route_error(&IoError::from(ErrorKind::NotFound)));
        assert!(is_missing_route_error(&IoError::from_raw_os_error(3)));
        assert!(!is_missing_route_error(&IoError::from(
            ErrorKind::PermissionDenied
        )));
    }

    #[tokio::test]
    async fn add_installs_the_host_route_via_the_gateway_then_the_tunnel_halves()
    -> StdResult<(), Box<dyn StdError>> {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(Some(GATEWAY)));
        expect_add(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, GATEWAY),
            Ok(()),
        );
        for route in build_tunnel_routes(INTERFACE_INDEX) {
            expect_add(&mut table, &mut sequence, route, Ok(()));
        }

        add_vpn_routes(&table, INTERFACE_INDEX, SERVER_IP).await?;
        Ok(())
    }

    #[tokio::test]
    async fn add_tolerates_routes_that_already_exist() -> StdResult<(), Box<dyn StdError>> {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(Some(GATEWAY)));
        expect_add(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, GATEWAY),
            Err(IoError::from(ErrorKind::AlreadyExists)),
        );
        for route in build_tunnel_routes(INTERFACE_INDEX) {
            expect_add(
                &mut table,
                &mut sequence,
                route,
                Err(IoError::from(ErrorKind::AlreadyExists)),
            );
        }

        add_vpn_routes(&table, INTERFACE_INDEX, SERVER_IP).await?;
        Ok(())
    }

    #[tokio::test]
    async fn add_without_a_default_gateway_still_installs_the_tunnel_routes()
    -> StdResult<(), Box<dyn StdError>> {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(None));
        for route in build_tunnel_routes(INTERFACE_INDEX) {
            expect_add(&mut table, &mut sequence, route, Ok(()));
        }

        add_vpn_routes(&table, INTERFACE_INDEX, SERVER_IP).await?;
        Ok(())
    }

    #[tokio::test]
    async fn add_rejects_an_unparsable_server_address_before_touching_the_table() {
        let table = MockRouteTable::new();

        let message = add_vpn_routes(&table, INTERFACE_INDEX, "not-an-address")
            .await
            .err()
            .map_or_else(String::new, |error| error.to_string());

        assert!(message.contains("not-an-address"), "{message}");
    }

    #[tokio::test]
    async fn remove_deletes_the_host_route_then_the_tunnel_halves_and_tolerates_absent_routes() {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(Some(GATEWAY)));
        expect_delete(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, GATEWAY),
            Err(IoError::from(ErrorKind::NotFound)),
        );
        for route in build_tunnel_routes(INTERFACE_INDEX) {
            expect_delete(
                &mut table,
                &mut sequence,
                route,
                Err(IoError::from_raw_os_error(3)),
            );
        }

        remove_vpn_routes(&table, INTERFACE_INDEX, SERVER_IP).await;
    }

    #[tokio::test]
    async fn gateway_change_moves_the_host_route_from_the_old_gateway_to_the_new_one() {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(Some(NEW_GATEWAY)));
        expect_delete(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, GATEWAY),
            Ok(()),
        );
        expect_add(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, NEW_GATEWAY),
            Ok(()),
        );
        let mut last_gateway = Some(GATEWAY);

        update_server_host_route(&table, SERVER_IP, &mut last_gateway).await;

        assert_eq!(last_gateway, Some(NEW_GATEWAY));
    }

    #[tokio::test]
    async fn unchanged_gateway_touches_no_route() {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(Some(GATEWAY)));
        let mut last_gateway = Some(GATEWAY);

        update_server_host_route(&table, SERVER_IP, &mut last_gateway).await;

        assert_eq!(last_gateway, Some(GATEWAY));
    }

    #[tokio::test]
    async fn losing_the_gateway_deletes_the_host_route_and_waits_for_a_new_one() {
        let mut table = MockRouteTable::new();
        let mut sequence = Sequence::new();
        expect_gateway_lookup(&mut table, &mut sequence, Ok(None));
        expect_delete(
            &mut table,
            &mut sequence,
            build_server_host_route(SERVER_ADDRESS, GATEWAY),
            Ok(()),
        );
        let mut last_gateway = Some(GATEWAY);

        update_server_host_route(&table, SERVER_IP, &mut last_gateway).await;

        assert_eq!(last_gateway, None);
    }
}
