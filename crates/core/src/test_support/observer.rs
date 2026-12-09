use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use crate::{
    cloud_provider::{CloudProviderName, InstanceInfo},
    error::{Error, ErrorPayload},
    instances::monitor::InstanceMonitorObserver,
    jobs::{
        JobObserver, JobStep, JobStepStatus, enable_region::EnableRegionObserver,
        provision_account::ProvisionAccountObserver, registry::SpawnJobState,
        spawn::SpawnJobObserver,
    },
    storage::ledger::LedgerEntry,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservedEvent {
    JobStarted,
    StepChanged {
        step_id: String,
        status: JobStepStatus,
    },
    InstanceLaunched {
        instance_id: String,
    },
    JobCompleted,
    JobFailed {
        message: String,
    },
    LongRunning {
        instance_id: String,
        running_for: Duration,
    },
    AutoTerminated {
        instance_id: String,
        notifications_enabled: bool,
    },
}

#[derive(Debug, Default)]
pub struct RecordingObserver {
    events: Mutex<Vec<ObservedEvent>>,
}

impl RecordingObserver {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn events(&self) -> Vec<ObservedEvent> {
        self.lock().clone()
    }

    fn record(&self, event: ObservedEvent) {
        self.lock().push(event);
    }

    fn lock(&self) -> MutexGuard<'_, Vec<ObservedEvent>> {
        self.events.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl JobObserver for RecordingObserver {
    fn on_step_changed(&self, step: &JobStep, status: JobStepStatus, _error: Option<ErrorPayload>) {
        self.record(ObservedEvent::StepChanged {
            step_id: step.id.clone(),
            status,
        });
    }
}

impl SpawnJobObserver for RecordingObserver {
    fn on_job_started(&self, _job: &SpawnJobState) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_instance_launched(&self, instance: &InstanceInfo) {
        self.record(ObservedEvent::InstanceLaunched {
            instance_id: instance.id.clone(),
        });
    }

    fn on_job_completed(&self, _instance: &InstanceInfo) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl ProvisionAccountObserver for RecordingObserver {
    fn on_job_started(&self, _job_id: &str, _steps: &[JobStep]) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_job_completed(&self, _provider: &CloudProviderName) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl EnableRegionObserver for RecordingObserver {
    fn on_job_started(&self, _job_id: &str, _steps: &[JobStep]) {
        self.record(ObservedEvent::JobStarted);
    }

    fn on_job_completed(&self, _region: &str) {
        self.record(ObservedEvent::JobCompleted);
    }

    fn on_job_failed(&self, error: &Error) {
        self.record(ObservedEvent::JobFailed {
            message: error.to_string(),
        });
    }
}

impl InstanceMonitorObserver for RecordingObserver {
    fn on_long_running(&self, entry: &LedgerEntry, running_for: Duration) {
        self.record(ObservedEvent::LongRunning {
            instance_id: entry.instance_id.clone(),
            running_for,
        });
    }

    fn on_auto_terminated(&self, entry: &LedgerEntry, notifications_enabled: bool) {
        self.record(ObservedEvent::AutoTerminated {
            instance_id: entry.instance_id.clone(),
            notifications_enabled,
        });
    }
}
