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
const ROUTE_EXISTS_OS_ERROR: i32 = 17;
const NETLINK_ROUTE_EXISTS_MESSAGE: &str = "File exists";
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

    if let Err(error) = add_every_vpn_route(table, interface_index, server_address).await {
        remove_vpn_routes(table, interface_index, server_ip).await;
        return Err(error);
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
    let current_gateway = table.find_default_gateway().await.ok().flatten();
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

async fn add_every_vpn_route<T: RouteTable>(
    table: &T,
    interface_index: u32,
    server_address: IpAddr,
) -> Result<()> {
    add_server_host_route(table, server_address).await?;
    for route in build_tunnel_routes(interface_index) {
        add_route(table, &route).await?;
    }
    Ok(())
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
        .find_default_gateway()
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
        Err(error) if is_existing_route_error(&error) => {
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

pub fn is_existing_route_error(error: &IoError) -> bool {
    error.kind() == ErrorKind::AlreadyExists
        || error.raw_os_error() == Some(ROUTE_EXISTS_OS_ERROR)
        || error.to_string().contains(NETLINK_ROUTE_EXISTS_MESSAGE)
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
mod tests;
