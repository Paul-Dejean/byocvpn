use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn notifies_when_a_server_has_run_for_longer_than_the_threshold()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: None,
        ..build_ledger_entry()
    });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: true,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });

    // When
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T02:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events(),
        [ObservedEvent::LongRunning {
            instance_id: "i-0123456789abcdef0".to_string(),
            running_for: Duration::from_secs(7200),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn stays_silent_when_the_server_has_run_for_less_than_the_threshold()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: None,
        ..build_ledger_entry()
    });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: true,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });

    // When
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T00:59:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(observer.events(), []);
    Ok(())
}

#[tokio::test]
async fn stays_silent_when_notifications_are_disabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: None,
        ..build_ledger_entry()
    });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: false,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });

    // When
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T02:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(observer.events(), []);
    Ok(())
}

#[tokio::test]
async fn notifies_once_when_ticked_again_before_another_threshold_has_passed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: None,
        ..build_ledger_entry()
    });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: true,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T02:00:00Z".parse()?,
    )
    .await;

    // When
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T02:59:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events(),
        [ObservedEvent::LongRunning {
            instance_id: "i-0123456789abcdef0".to_string(),
            running_for: Duration::from_secs(7200),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn notifies_again_when_another_threshold_has_passed_since_the_last_notice()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: None,
        ..build_ledger_entry()
    });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: true,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T02:00:00Z".parse()?,
    )
    .await;

    // When
    run_monitor_tick_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T03:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events(),
        [
            ObservedEvent::LongRunning {
                instance_id: "i-0123456789abcdef0".to_string(),
                running_for: Duration::from_secs(7200),
            },
            ObservedEvent::LongRunning {
                instance_id: "i-0123456789abcdef0".to_string(),
                running_for: Duration::from_secs(10800),
            },
        ]
    );
    Ok(())
}
