use std::{io::Result as IoResult, net::IpAddr};

use async_trait::async_trait;
use ipnet::IpNet;
use net_route::{Handle, Route};

pub type SystemRouteTable = NetRouteTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteTarget {
    Gateway(IpAddr),
    Interface(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteEntry {
    pub destination: IpNet,
    pub target: RouteTarget,
}

#[async_trait]
pub trait RouteTable: Send + Sync {
    async fn find_default_gateway(&self) -> IoResult<Option<IpAddr>>;
    async fn add(&self, route: &RouteEntry) -> IoResult<()>;
    async fn delete(&self, route: &RouteEntry) -> IoResult<()>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NetRouteTable;

impl RouteEntry {
    pub const fn new(destination: IpNet, target: RouteTarget) -> Self {
        Self {
            destination,
            target,
        }
    }

    fn build_native_route(&self) -> Route {
        let route = Route::new(self.destination.addr(), self.destination.prefix_len());
        match self.target {
            RouteTarget::Gateway(gateway) => route.with_gateway(gateway),
            RouteTarget::Interface(interface_index) => route.with_ifindex(interface_index),
        }
    }
}

#[async_trait]
impl RouteTable for NetRouteTable {
    async fn find_default_gateway(&self) -> IoResult<Option<IpAddr>> {
        let default_route = Handle::new()?.default_route().await?;
        Ok(default_route.and_then(|route| route.gateway))
    }

    async fn add(&self, route: &RouteEntry) -> IoResult<()> {
        let handle = Handle::new()?;
        let native_route = bind_gateway_route_to_its_interface(&handle, route).await?;
        handle.add(&native_route).await
    }

    async fn delete(&self, route: &RouteEntry) -> IoResult<()> {
        let handle = Handle::new()?;
        let native_route = bind_gateway_route_to_its_interface(&handle, route).await?;
        handle.delete(&native_route).await
    }
}

pub const fn build_system_route_table() -> SystemRouteTable {
    NetRouteTable
}

async fn bind_gateway_route_to_its_interface(
    handle: &Handle,
    route: &RouteEntry,
) -> IoResult<Route> {
    let native_route = route.build_native_route();
    let RouteTarget::Gateway(gateway) = route.target else {
        return Ok(native_route);
    };
    if !cfg!(windows) {
        return Ok(native_route);
    }
    let gateway_interface_index = handle
        .default_route()
        .await?
        .filter(|default_route| default_route.gateway == Some(gateway))
        .and_then(|default_route| default_route.ifindex);
    Ok(match gateway_interface_index {
        Some(interface_index) => native_route.with_ifindex(interface_index),
        None => native_route,
    })
}
