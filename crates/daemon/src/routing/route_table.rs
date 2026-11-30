use std::{io::Result as IoResult, net::IpAddr};

use async_trait::async_trait;
use ipnet::IpNet;
#[cfg(test)]
use mockall::automock;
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

#[cfg_attr(test, automock)]
#[async_trait]
pub trait RouteTable: Send + Sync {
    async fn default_gateway(&self) -> IoResult<Option<IpAddr>>;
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
    async fn default_gateway(&self) -> IoResult<Option<IpAddr>> {
        let default_route = Handle::new()?.default_route().await?;
        Ok(default_route.and_then(|route| route.gateway))
    }

    async fn add(&self, route: &RouteEntry) -> IoResult<()> {
        Handle::new()?.add(&route.build_native_route()).await
    }

    async fn delete(&self, route: &RouteEntry) -> IoResult<()> {
        Handle::new()?.delete(&route.build_native_route()).await
    }
}

pub const fn system_route_table() -> SystemRouteTable {
    NetRouteTable
}
