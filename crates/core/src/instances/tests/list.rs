use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn returns_the_instances_of_every_configured_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let other_provider = TestProvider::new(CloudProviderName::Gcp).with_instance(InstanceInfo {
        id: "gcp-instance-1".to_string(),
        provider: CloudProviderName::Gcp,
        region: "europe-west9".to_string(),
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(
            TestProviderFactory::new()
                .with_provider(&provider)
                .with_provider(&other_provider),
        ),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [
            build_instance(),
            InstanceInfo {
                id: "gcp-instance-1".to_string(),
                provider: CloudProviderName::Gcp,
                region: "europe-west9".to_string(),
                ..build_instance()
            }
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_only_the_instances_of_the_requested_provider() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let other_provider = TestProvider::new(CloudProviderName::Gcp).with_instance(InstanceInfo {
        id: "gcp-instance-1".to_string(),
        provider: CloudProviderName::Gcp,
        region: "europe-west9".to_string(),
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(
            TestProviderFactory::new()
                .with_provider(&provider)
                .with_provider(&other_provider),
        ),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, Some(CloudProviderName::Gcp), None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            region: "europe-west9".to_string(),
            ..build_instance()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn returns_only_the_instances_of_the_requested_region() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_instance(build_instance())
        .with_instance(InstanceInfo {
            id: "i-0fedcba9876543210".to_string(),
            region: "us-east-1".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, Some("us-east-1")).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            id: "i-0fedcba9876543210".to_string(),
            region: "us-east-1".to_string(),
            ..build_instance()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_instances_of_the_other_providers_when_one_provider_fails()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let other_provider = TestProvider::new(CloudProviderName::Gcp)
        .failing(ProviderOperation::ListInstances, "quota exceeded");
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(
            TestProviderFactory::new()
                .with_provider(&provider)
                .with_provider(&other_provider),
        ),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, [build_instance()]);
    Ok(())
}

#[tokio::test]
async fn reports_the_provider_and_its_error_when_one_provider_fails()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let other_provider = TestProvider::new(CloudProviderName::Gcp)
        .failing(ProviderOperation::ListInstances, "quota exceeded");
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(
            TestProviderFactory::new()
                .with_provider(&provider)
                .with_provider(&other_provider),
        ),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing
            .failures
            .first()
            .map(|failure| (failure.provider, failure.error.to_string())),
        Some((CloudProviderName::Gcp, "quota exceeded".to_string()))
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_an_instance_the_provider_reports_terminated() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Terminated,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, []);
    Ok(())
}

#[tokio::test]
async fn leaves_out_an_instance_the_provider_reports_terminating()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Terminating,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, []);
    Ok(())
}

#[tokio::test]
async fn leaves_out_an_instance_the_provider_is_still_creating() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Spawning,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, []);
    Ok(())
}

#[tokio::test]
async fn leaves_out_an_instance_whose_state_is_unknown() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Unknown,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, []);
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_the_provider_reports_its_instance_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Terminated,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_the_provider_reports_its_instance_terminating()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Terminating,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_the_ledger_entry_open_when_the_provider_is_still_creating_its_instance()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Spawning,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [build_ledger_entry()]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_ledger_entry_open_when_the_state_of_its_instance_is_unknown()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Unknown,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [build_ledger_entry()]
    );
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_its_instance_is_no_longer_listed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_the_ledger_entry_open_when_its_provider_cannot_be_listed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .failing(ProviderOperation::ListInstances, "quota exceeded");
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [build_ledger_entry()]
    );
    Ok(())
}

#[tokio::test]
async fn is_installing_when_the_server_reports_it_is_still_setting_up()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new().with_status("203.0.113.10", ProbeStatus::Installing)),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            state: InstanceState::Installing,
            ..build_instance()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn is_in_error_with_the_reason_when_the_server_reports_a_failed_setup()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new().with_status(
            "203.0.113.10",
            ProbeStatus::Error("wg-quick failed".to_string()),
        )),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            state: InstanceState::Error,
            error_reason: Some("wg-quick failed".to_string()),
            ..build_instance()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn records_the_setup_as_complete_when_the_server_reports_ready()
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
    context.ledger.insert_entry(LedgerEntry {
        setup_complete: false,
        ..build_ledger_entry()
    });

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [LedgerEntry {
            setup_complete: true,
            ..build_ledger_entry()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn is_installing_when_a_spawn_job_is_still_running_for_the_instance()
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
    context.spawn_jobs.register(SpawnJob {
        job_id: "aws-1767225600000".to_string(),
        steps: Vec::new(),
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
        capacity_mode: CapacityMode::OnDemand,
    });
    context
        .spawn_jobs
        .set_instance_id("aws-1767225600000", "i-0123456789abcdef0".to_string());

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            state: InstanceState::Installing,
            ..build_instance()
        }]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_a_stopped_instance_stopped_when_its_server_does_not_answer()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(InstanceInfo {
        state: InstanceState::Stopped,
        ..build_instance()
    });
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new().with_status("203.0.113.10", ProbeStatus::Installing)),
    )?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing.instances,
        [InstanceInfo {
            state: InstanceState::Stopped,
            ..build_instance()
        }]
    );
    Ok(())
}
