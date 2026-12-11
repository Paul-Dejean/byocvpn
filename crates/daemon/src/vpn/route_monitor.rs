use futures::StreamExt;
use net_route::Handle as RouteHandle;
use tokio::{sync::watch, task::JoinHandle};
use tracing::{debug, warn};

use crate::routing::{
    route_table::{RouteTable, build_system_route_table},
    routes::update_server_host_route,
};

pub fn spawn_route_monitor_task(
    server_ip: String,
    mut route_monitor_shutdown_rx: watch::Receiver<()>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let route_handle = match RouteHandle::new() {
            Ok(handle) => handle,
            Err(error) => {
                warn!(%error, "failed to create route handle");
                return;
            }
        };

        let route_table = build_system_route_table();
        let mut last_gateway = route_table.find_default_gateway().await.ok().flatten();

        let stream = route_handle.route_listen_stream();
        futures::pin_mut!(stream);

        loop {
            tokio::select! {
                Some(_event) = StreamExt::next(&mut stream) => {
                    update_server_host_route(&route_table, &server_ip, &mut last_gateway).await;
                }
                _ = route_monitor_shutdown_rx.changed() => {
                    debug!("stopping");
                    break;
                }
            }
        }
    })
}
