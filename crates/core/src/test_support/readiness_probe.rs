use std::collections::BTreeMap;

use async_trait::async_trait;

use crate::instances::connectivity::{ProbeStatus, ReadinessProbe};

#[derive(Debug, Clone, Default)]
pub struct TestReadinessProbe {
    statuses: BTreeMap<String, ProbeStatus>,
}

impl TestReadinessProbe {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_status(mut self, ip_address: &str, status: ProbeStatus) -> Self {
        self.statuses.insert(ip_address.to_string(), status);
        self
    }
}

#[async_trait]
impl ReadinessProbe for TestReadinessProbe {
    async fn probe_status(&self, ip_address: &str) -> ProbeStatus {
        self.statuses
            .get(ip_address)
            .cloned()
            .unwrap_or(ProbeStatus::Ready)
    }
}
