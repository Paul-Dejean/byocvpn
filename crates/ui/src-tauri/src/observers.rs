pub mod enable_region;
pub mod provision_account;
pub mod spawn;

use tauri::ipc::{Channel, IpcResponse};
use tracing::warn;

fn send_channel_event<Event: IpcResponse>(channel: &Channel<Event>, event: Event) {
    if let Err(error) = channel.send(event) {
        warn!(%error, "failed to send job event to the frontend");
    }
}
