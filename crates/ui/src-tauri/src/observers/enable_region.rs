use byocvpn_core::{
    cloud_provider::{JobStep, JobStepStatus},
    error::{Error, ErrorPayload},
    jobs::{JobObserver, enable_region::EnableRegionObserver},
};
use serde::Serialize;
use tauri::ipc::Channel;

use crate::observers::send_channel_event;

#[derive(Clone, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EnableRegionEvent {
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
        region: String,
    },
    Failed {
        error: ErrorPayload,
    },
}

pub struct EnableRegionEventForwarder {
    channel: Channel<EnableRegionEvent>,
}

impl EnableRegionEventForwarder {
    pub const fn new(channel: Channel<EnableRegionEvent>) -> Self {
        Self { channel }
    }
}

impl JobObserver for EnableRegionEventForwarder {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, error: Option<ErrorPayload>) {
        send_channel_event(
            &self.channel,
            EnableRegionEvent::Progress {
                step_id: step.id.clone(),
                status,
                error,
            },
        );
    }
}

impl EnableRegionObserver for EnableRegionEventForwarder {
    fn on_job_started(&self, job_id: &str, steps: &[JobStep]) {
        send_channel_event(
            &self.channel,
            EnableRegionEvent::Started {
                job_id: job_id.to_string(),
                steps: steps.to_vec(),
            },
        );
    }

    fn on_job_completed(&self, region: &str) {
        send_channel_event(
            &self.channel,
            EnableRegionEvent::Complete {
                region: region.to_string(),
            },
        );
    }

    fn on_job_failed(&self, error: &Error) {
        send_channel_event(
            &self.channel,
            EnableRegionEvent::Failed {
                error: error.to_payload(),
            },
        );
    }
}
