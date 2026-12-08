use byocvpn_core::{
    cloud_provider::{CloudProviderName, JobStep, JobStepStatus},
    error::{Error, ErrorPayload},
    jobs::{JobObserver, provision_account::ProvisionAccountObserver},
};
use serde::Serialize;
use tauri::ipc::Channel;

use crate::observers::send_channel_event;

#[derive(Clone, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProvisionAccountEvent {
    #[serde(rename_all = "camelCase")]
    Started {
        job_id: String,
        steps: Vec<JobStep>,
    },
    #[serde(rename_all = "camelCase")]
    Progress {
        step_id: String,
        status: JobStepStatus,
        error: Option<ErrorPayload>,
    },
    Complete {
        provider: CloudProviderName,
    },
    Failed {
        error: ErrorPayload,
    },
}

pub struct ProvisionAccountEventForwarder {
    channel: Channel<ProvisionAccountEvent>,
}

impl ProvisionAccountEventForwarder {
    pub const fn new(channel: Channel<ProvisionAccountEvent>) -> Self {
        Self { channel }
    }
}

impl JobObserver for ProvisionAccountEventForwarder {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, error: Option<ErrorPayload>) {
        send_channel_event(
            &self.channel,
            ProvisionAccountEvent::Progress {
                step_id: step.id.clone(),
                status,
                error,
            },
        );
    }
}

impl ProvisionAccountObserver for ProvisionAccountEventForwarder {
    fn on_job_started(&self, job_id: &str, steps: &[JobStep]) {
        send_channel_event(
            &self.channel,
            ProvisionAccountEvent::Started {
                job_id: job_id.to_string(),
                steps: steps.to_vec(),
            },
        );
    }

    fn on_job_completed(&self, provider: &CloudProviderName) {
        send_channel_event(
            &self.channel,
            ProvisionAccountEvent::Complete {
                provider: *provider,
            },
        );
    }

    fn on_job_failed(&self, error: &Error) {
        send_channel_event(
            &self.channel,
            ProvisionAccountEvent::Failed {
                error: error.to_payload(),
            },
        );
    }
}
