use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProviderName},
    daemon::session::{connect, disconnect},
    instances::{list_instances, monitor::run_auto_terminate_check_at},
    jobs::spawn::run_spawn_job,
    storage::settings::{AutoTerminateSettings, DurationUnit},
    test_support::{
        ObservedEvent, RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory,
        TestReadinessProbe,
    },
};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{build_connect_target, open_context};

#[tokio::test]
async fn terminates_the_spawned_server_when_it_was_never_connected_to_past_the_threshold()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_the_spawned_server_when_the_user_is_connected_to_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    connect(&context, build_connect_target()).await?;

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        provider
            .instances()
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_server_when_the_user_has_just_disconnected_from_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    connect(&context, build_connect_target()).await?;
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;
    disconnect(&daemon).await?;
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T01:00:00Z".parse()?,
    )
    .await;

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T01:09:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        provider
            .instances()
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn terminates_the_server_when_the_threshold_has_passed_since_the_user_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    connect(&context, build_connect_target()).await?;
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;
    disconnect(&daemon).await?;
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T01:00:00Z".parse()?,
    )
    .await;

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T01:10:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(provider.instances(), []);
    Ok(())
}

#[tokio::test]
async fn lists_no_server_when_the_idle_server_was_terminated() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(listing.instances, []);
    Ok(())
}

#[tokio::test]
async fn tells_the_host_which_server_it_terminated_when_the_spawned_server_went_unused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 10,
            auto_terminate_unit: DurationUnit::Minutes,
        });
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    run_auto_terminate_check_at(
        &context,
        &daemon,
        &observer,
        "2099-01-01T00:00:00Z".parse()?,
    )
    .await;

    // Then
    assert_eq!(
        observer.events().last(),
        Some(&ObservedEvent::AutoTerminated {
            instance_id: "i-0123456789abcdef0".to_string(),
            notifications_enabled: false,
        })
    );
    Ok(())
}
