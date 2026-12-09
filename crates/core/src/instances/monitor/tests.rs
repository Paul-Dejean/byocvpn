mod auto_terminate;
mod idle_expiry;
mod uptime_notice;

use std::{error::Error as StdError, result::Result as StdResult, sync::Arc, time::Duration};

use tempfile::tempdir;

use super::*;
use crate::{
    cloud_provider::CloudProviderName,
    storage::settings::{AutoTerminateSettings, DurationUnit, NotificationSettings},
    test_support::{
        ObservedEvent, ProviderOperation, RecordingObserver, TestDaemonClient, TestProvider,
        TestProviderFactory, TestReadinessProbe, build_connected_instance, build_instance,
        build_ledger_entry,
    },
    tunnel::{TunnelState, VpnStatus},
};
