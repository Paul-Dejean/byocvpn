use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn terminates_a_server_when_it_has_been_idle_for_longer_than_the_threshold()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T01:11:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn terminates_a_server_when_it_has_been_idle_for_exactly_the_threshold()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T01:10:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_a_server_when_it_has_been_idle_for_less_than_the_threshold()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T01:09:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn keeps_the_server_the_vpn_is_connected_to_when_its_idle_time_has_expired()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().connected_to(build_connected_instance());
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn keeps_an_expired_server_when_auto_terminate_is_disabled()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: false,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn keeps_an_expired_server_when_the_threshold_is_zero() -> StdResult<(), Box<dyn StdError>> {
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 0,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn waits_five_minutes_when_the_threshold_is_shorter_than_five_minutes()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 1,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T01:04:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn keeps_an_expired_server_when_the_vpn_status_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().rejecting_commands("daemon is busy");
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn keeps_an_expired_server_when_the_vpn_is_connected_to_an_unidentified_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().with_status(VpnStatus {
        state: TunnelState::Connected,
        ..VpnStatus::disconnected()
    });
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn does_not_start_counting_idle_time_when_the_vpn_status_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().rejecting_commands("daemon is busy");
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

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T03:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [build_ledger_entry()]
    );
    Ok(())
}

#[tokio::test]
async fn terminates_an_expired_server_when_the_daemon_is_not_running()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().stopped();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_the_idle_server_is_terminated()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn starts_counting_idle_time_when_the_vpn_is_not_connected_to_the_server()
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

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T03:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [LedgerEntry {
            idle_since: Some("2026-01-01T03:00:00Z".parse()?),
            ..build_ledger_entry()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_idle_time_already_counted_when_the_server_is_still_idle()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T03:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [LedgerEntry {
            idle_since: Some("2026-01-01T01:00:00Z".parse()?),
            ..build_ledger_entry()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn stops_counting_idle_time_when_the_vpn_is_connected_to_the_server()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().connected_to(build_connected_instance());
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T03:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [LedgerEntry {
            idle_since: None,
            ..build_ledger_entry()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn tells_the_host_which_server_was_terminated() -> StdResult<(), Box<dyn StdError>> {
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events(),
        [ObservedEvent::AutoTerminated {
            instance_id: "i-0123456789abcdef0".to_string(),
            notifications_enabled: false,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn tells_the_host_that_notifications_are_enabled_when_they_are()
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
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    context
        .settings
        .save_notification_settings(NotificationSettings {
            notification_enabled: true,
            notification_threshold_minutes: 60,
            notification_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events(),
        [ObservedEvent::AutoTerminated {
            instance_id: "i-0123456789abcdef0".to_string(),
            notifications_enabled: true,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn tells_the_host_nothing_when_the_provider_cannot_terminate()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_instance(build_instance())
        .failing(ProviderOperation::TerminateInstance, "access denied");
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context.ledger.insert_entry(LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    });
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2026-01-01T05:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(observer.events(), []);
    Ok(())
}
