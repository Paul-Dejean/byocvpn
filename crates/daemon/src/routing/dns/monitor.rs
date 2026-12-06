use std::{
    io::Result as IoResult,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use byocvpn_core::error::Result;
use tokio::{
    sync::watch::{Receiver, Sender, channel},
    task::spawn_blocking,
    time::interval,
};
use tracing::warn;

use super::DnsOverride;

#[derive(Debug)]
pub struct MonitoredDnsOverride<O: DnsOverride + 'static> {
    dns_override: Arc<Mutex<O>>,
    monitor_shutdown: Option<Sender<()>>,
}

impl<O: DnsOverride + 'static> MonitoredDnsOverride<O> {
    pub fn start(dns_override: O) -> Self {
        let dns_override = Arc::new(Mutex::new(dns_override));
        let monitor_shutdown = O::ENFORCEMENT_INTERVAL.map(|enforcement_interval| {
            let (monitor_shutdown, monitor_shutdown_receiver) = channel(());
            drop(tokio::spawn(run_enforcement_loop(
                Arc::clone(&dns_override),
                enforcement_interval,
                monitor_shutdown_receiver,
            )));
            monitor_shutdown
        });
        Self {
            dns_override,
            monitor_shutdown,
        }
    }

    fn stop_monitor(&mut self) {
        drop(self.monitor_shutdown.take());
    }
}

impl<O: DnsOverride + 'static> DnsOverride for MonitoredDnsOverride<O> {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()> {
        self.stop_monitor();
        lock_dns_override(&self.dns_override).restore_previous_dns_configuration()
    }

    fn enforce_override(&mut self) -> Result<()> {
        lock_dns_override(&self.dns_override).enforce_override()
    }
}

impl<O: DnsOverride + 'static> Drop for MonitoredDnsOverride<O> {
    fn drop(&mut self) {
        self.stop_monitor();
    }
}

async fn run_enforcement_loop<O: DnsOverride + 'static>(
    dns_override: Arc<Mutex<O>>,
    enforcement_interval: Duration,
    mut monitor_shutdown: Receiver<()>,
) {
    let mut ticker = interval(enforcement_interval);
    ticker.tick().await;
    loop {
        tokio::select! {
            _ = ticker.tick() => {}
            _ = monitor_shutdown.changed() => break,
        }
        let shared_dns_override = Arc::clone(&dns_override);
        let enforcement =
            spawn_blocking(move || lock_dns_override(&shared_dns_override).enforce_override())
                .await;
        match enforcement {
            Ok(Ok(())) => {}
            Ok(Err(error)) => warn!(%error, "failed to enforce the dns override"),
            Err(error) => warn!(%error, "dns enforcement task failed"),
        }
    }
}

fn lock_dns_override<O>(dns_override: &Mutex<O>) -> MutexGuard<'_, O> {
    dns_override.lock().unwrap_or_else(PoisonError::into_inner)
}
