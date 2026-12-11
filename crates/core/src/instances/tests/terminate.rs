use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn removes_the_instance_from_the_provider() -> StdResult<(), Box<dyn StdError>> {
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

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_the_instance_is_terminated()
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
    context.ledger.insert_entry(build_ledger_entry());

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn deletes_the_saved_config_of_the_instance() -> StdResult<(), Box<dyn StdError>> {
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
    create_dir_all(directory.path().join("configs"))?;
    write(
        directory
            .path()
            .join("configs/aws-eu-west-3-i-0123456789abcdef0.conf"),
        "[Interface]\n",
    )?;

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(
        directory
            .path()
            .join("configs/aws-eu-west-3-i-0123456789abcdef0.conf")
            .exists(),
        false
    );
    Ok(())
}

#[tokio::test]
async fn disconnects_first_when_the_vpn_is_connected_to_the_instance()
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

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(daemon.status(), VpnStatus::disconnected());
    Ok(())
}

#[tokio::test]
async fn stays_connected_when_another_instance_is_terminated() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new().connected_to(ConnectedInstance {
        instance_id: "i-0fedcba9876543210".to_string(),
        ..build_connected_instance()
    });
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(daemon.commands_received(), [DaemonCommand::Status]);
    Ok(())
}

#[tokio::test]
async fn terminates_when_the_daemon_is_not_running() -> StdResult<(), Box<dyn StdError>> {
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

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn fails_with_the_error_of_the_provider_when_it_cannot_terminate()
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

    // When
    let message = terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "access denied");
    Ok(())
}

#[tokio::test]
async fn succeeds_when_the_provider_no_longer_has_the_instance() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).failing_as_not_found(
        ProviderOperation::TerminateInstance,
        "instance i-0123456789abcdef0 does not exist",
    );
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    let outcome = terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn closes_the_ledger_entry_when_the_provider_no_longer_has_the_instance()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).failing_as_not_found(
        ProviderOperation::TerminateInstance,
        "instance i-0123456789abcdef0 does not exist",
    );
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    context.ledger.insert_entry(build_ledger_entry());

    // When
    drop(
        terminate_instance(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "i-0123456789abcdef0",
        )
        .await,
    );

    // Then
    assert_eq!(context.ledger.list_running_entries(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_the_ledger_entry_open_when_the_provider_cannot_terminate()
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
    context.ledger.insert_entry(build_ledger_entry());

    // When
    drop(
        terminate_instance(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "i-0123456789abcdef0",
        )
        .await,
    );

    // Then
    assert_eq!(
        context.ledger.list_running_entries(),
        [build_ledger_entry()]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_instance_when_the_vpn_status_cannot_be_read() -> StdResult<(), Box<dyn StdError>>
{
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

    // When
    drop(
        terminate_instance(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "i-0123456789abcdef0",
        )
        .await,
    );

    // Then
    assert_eq!(provider.instances(), [build_instance()]);
    Ok(())
}
