use std::{error::Error as StdError, result::Result as StdResult, time::Duration};

use pretty_assertions::assert_eq;
use tokio::{
    sync::mpsc::{UnboundedSender, unbounded_channel},
    time::timeout,
};

use super::*;

struct RecordingDnsOverride {
    enforcements: UnboundedSender<()>,
}

struct RecordingSubscription {
    releases: UnboundedSender<()>,
}

impl DnsOverride for RecordingDnsOverride {
    fn restore_previous_dns_configuration(&mut self) -> IoResult<()> {
        Ok(())
    }

    fn enforce_override(&mut self) -> Result<()> {
        let _delivered = self.enforcements.send(());
        Ok(())
    }
}

impl Drop for RecordingSubscription {
    fn drop(&mut self) {
        let _delivered = self.releases.send(());
    }
}

#[tokio::test]
async fn enforces_the_override_when_a_settings_change_is_notified()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (enforcements, mut enforcements_seen) = unbounded_channel();
    let (releases, _releases_seen) = unbounded_channel();
    let (changes_sender, changes) = unbounded_channel();
    let _monitored = MonitoredDnsOverride::start(
        RecordingDnsOverride { enforcements },
        Some((RecordingSubscription { releases }, changes)),
    );

    // When
    changes_sender.send(())?;

    // Then
    assert_eq!(
        timeout(Duration::from_secs(5), enforcements_seen.recv()).await?,
        Some(())
    );
    Ok(())
}

#[tokio::test]
async fn releases_the_settings_subscription_when_the_override_is_restored()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (enforcements, _enforcements_seen) = unbounded_channel();
    let (releases, mut releases_seen) = unbounded_channel();
    let (_changes_sender, changes) = unbounded_channel();
    let mut monitored = MonitoredDnsOverride::start(
        RecordingDnsOverride { enforcements },
        Some((RecordingSubscription { releases }, changes)),
    );

    // When
    monitored.restore_previous_dns_configuration()?;

    // Then
    assert_eq!(
        timeout(Duration::from_secs(5), releases_seen.recv()).await?,
        Some(())
    );
    Ok(())
}
