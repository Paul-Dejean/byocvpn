use byocvpn_core::{
    cloud_provider::{InstanceInfo, JobStep, JobStepStatus},
    error::{Error, ErrorPayload},
    job_registry::SpawnJobState,
    jobs::{JobObserver, spawn::SpawnJobObserver},
};
use serde::Serialize;
use tauri::{AppHandle, Manager, ipc::Channel};
use tauri_plugin_notification::NotificationExt;
use tracing::warn;

use crate::observers::send_channel_event;

#[derive(Clone, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SpawnInstanceEvent {
    Started {
        job: SpawnJobState,
    },
    #[serde(rename_all = "camelCase")]
    Progress {
        step_id: String,
        status: JobStepStatus,
        error: Option<ErrorPayload>,
    },
    InstanceLaunched {
        instance: InstanceInfo,
    },
    Complete {
        instance: InstanceInfo,
    },
    Failed {
        error: ErrorPayload,
    },
}

pub struct SpawnEventForwarder {
    app_handle: AppHandle,
    channel: Channel<SpawnInstanceEvent>,
}

impl SpawnEventForwarder {
    pub const fn new(app_handle: AppHandle, channel: Channel<SpawnInstanceEvent>) -> Self {
        Self {
            app_handle,
            channel,
        }
    }
}

impl JobObserver for SpawnEventForwarder {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, error: Option<ErrorPayload>) {
        send_channel_event(
            &self.channel,
            SpawnInstanceEvent::Progress {
                step_id: step.id.clone(),
                status,
                error,
            },
        );
    }
}

impl SpawnJobObserver for SpawnEventForwarder {
    fn on_job_started(&self, job: &SpawnJobState) {
        send_channel_event(
            &self.channel,
            SpawnInstanceEvent::Started { job: job.clone() },
        );
    }

    fn on_instance_launched(&self, instance: &InstanceInfo) {
        send_channel_event(
            &self.channel,
            SpawnInstanceEvent::InstanceLaunched {
                instance: instance.clone(),
            },
        );
    }

    fn on_job_completed(&self, instance: &InstanceInfo) {
        notify_server_deployed(&self.app_handle, instance);
        send_channel_event(
            &self.channel,
            SpawnInstanceEvent::Complete {
                instance: instance.clone(),
            },
        );
    }

    fn on_job_failed(&self, error: &Error) {
        send_channel_event(
            &self.channel,
            SpawnInstanceEvent::Failed {
                error: error.to_payload(),
            },
        );
    }
}

fn notify_server_deployed(app_handle: &AppHandle, instance: &InstanceInfo) {
    if has_focused_window(app_handle) {
        return;
    }

    let body = format!(
        "Your {} server in {} is ready to connect.",
        instance.provider.to_string().to_uppercase(),
        instance.region
    );
    if let Err(error) = app_handle
        .notification()
        .builder()
        .title("ByocVPN — Server Ready")
        .body(&body)
        .show()
    {
        warn!(%error, "failed to send server-deployed notification");
    }
}

fn has_focused_window(app_handle: &AppHandle) -> bool {
    app_handle.webview_windows().values().any(|window| {
        window.is_visible().unwrap_or(false)
            && window.is_focused().unwrap_or(false)
            && !window.is_minimized().unwrap_or(false)
    })
}
