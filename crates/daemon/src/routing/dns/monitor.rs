use std::{
    io::Result as IoResult,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use byocvpn_core::error::Result;
use tokio::{
    sync::{
        mpsc::UnboundedReceiver,
        watch::{Receiver, Sender, channel},
    },
    task::spawn_blocking,
};
use tracing::warn;

use super::DnsOverride;

#[derive(Debug)]
pub struct MonitoredDnsOverride<O: DnsOverride + 'static> {
    dns_override: Arc<Mutex<O>>,
    monitor_shutdown: Option<Sender<()>>,
}

impl<O: DnsOverride + 'static> MonitoredDnsOverride<O> {
    pub fn start<S: Send + 'static>(
        dns_override: O,
        watched_settings: Option<(S, UnboundedReceiver<()>)>,
    ) -> Self {
        let dns_override = Arc::new(Mutex::new(dns_override));
        let monitor_shutdown = watched_settings.map(|(subscription, changes)| {
            let (monitor_shutdown, monitor_shutdown_receiver) = channel(());
            drop(tokio::spawn(run_enforcement_loop(
                Arc::clone(&dns_override),
                subscription,
                changes,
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

async fn run_enforcement_loop<O: DnsOverride + 'static, S: Send + 'static>(
    dns_override: Arc<Mutex<O>>,
    subscription: S,
    mut changes: UnboundedReceiver<()>,
    mut monitor_shutdown: Receiver<()>,
) {
    loop {
        tokio::select! {
            change = changes.recv() => {
                if change.is_none() {
                    break;
                }
            }
            _ = monitor_shutdown.changed() => break,
        }
        while changes.try_recv().is_ok() {}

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
    drop(subscription);
}

fn lock_dns_override<O>(dns_override: &Mutex<O>) -> MutexGuard<'_, O> {
    dns_override.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
