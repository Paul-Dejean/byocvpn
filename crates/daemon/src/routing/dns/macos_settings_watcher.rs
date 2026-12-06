use std::{
    io::{Error as IoError, Result as IoResult},
    sync::mpsc::{SyncSender, sync_channel},
    thread::Builder as ThreadBuilder,
};

use system_configuration::{
    core_foundation::{
        array::CFArray,
        runloop::{CFRunLoop, kCFRunLoopCommonModes},
        string::CFString,
    },
    dynamic_store::{SCDynamicStore, SCDynamicStoreBuilder, SCDynamicStoreCallBackContext},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tracing::debug;

const STORE_NAME: &str = "byocvpn-dns-settings-watcher";
const WATCHER_THREAD_NAME: &str = "dns-settings-watcher";
const SERVICE_ORDER_KEY: &str = "Setup:/Network/Global/IPv4";
const SERVICE_SETTINGS_PATTERN: &str = "Setup:/Network/Service/.*";

#[derive(Debug)]
pub struct DnsSettingsSubscription {
    run_loop: CFRunLoop,
}

impl Drop for DnsSettingsSubscription {
    fn drop(&mut self) {
        self.run_loop.stop();
        debug!("dns settings watcher stopped");
    }
}

pub fn watch_dns_settings() -> IoResult<(DnsSettingsSubscription, UnboundedReceiver<()>)> {
    let (changes_sender, changes) = unbounded_channel();
    let (started_sender, started) = sync_channel(1);
    ThreadBuilder::new()
        .name(WATCHER_THREAD_NAME.to_string())
        .spawn(move || run_settings_watcher(changes_sender, &started_sender))?;
    let run_loop = started.recv().map_err(IoError::other)??;
    Ok((DnsSettingsSubscription { run_loop }, changes))
}

fn run_settings_watcher(
    changes_sender: UnboundedSender<()>,
    started_sender: &SyncSender<IoResult<CFRunLoop>>,
) {
    let _store = match register_settings_notifications(changes_sender) {
        Ok(store) => store,
        Err(error) => {
            drop(started_sender.send(Err(error)));
            return;
        }
    };
    drop(started_sender.send(Ok(CFRunLoop::get_current())));
    CFRunLoop::run_current();
}

fn register_settings_notifications(
    changes_sender: UnboundedSender<()>,
) -> IoResult<SCDynamicStore> {
    let store = SCDynamicStoreBuilder::new(STORE_NAME)
        .callback_context(SCDynamicStoreCallBackContext {
            callout: forward_settings_change,
            info: changes_sender,
        })
        .build()
        .ok_or_else(|| IoError::other("failed to open the system configuration store"))?;

    let watched_keys = CFArray::from_CFTypes(&[CFString::from(SERVICE_ORDER_KEY)]);
    let watched_patterns = CFArray::from_CFTypes(&[CFString::from(SERVICE_SETTINGS_PATTERN)]);
    if !store.set_notification_keys(&watched_keys, &watched_patterns) {
        return Err(IoError::other(
            "failed to register for network settings notifications",
        ));
    }

    let run_loop_source = store
        .create_run_loop_source()
        .ok_or_else(|| IoError::other("failed to create the settings notification source"))?;
    let common_modes = unsafe { kCFRunLoopCommonModes };
    CFRunLoop::get_current().add_source(&run_loop_source, common_modes);
    Ok(store)
}

fn forward_settings_change(
    _store: SCDynamicStore,
    _changed_keys: CFArray<CFString>,
    changes_sender: &mut UnboundedSender<()>,
) {
    if changes_sender.send(()).is_err() {
        debug!("dns settings change ignored, nothing is listening");
    }
}
