use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProviderName},
    daemon::session::connect,
    jobs::{region_preparation::ensure_region_ready, spawn::run_spawn_job},
    storage::settings::{AutoTerminateSettings, DurationUnit},
    test_support::{
        RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory, TestReadinessProbe,
        build_connected_instance,
    },
    tunnel::{TunnelState, VpnStatus},
};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{build_connect_target, open_context};

#[tokio::test]
async fn does_not_prepare_the_region_again_when_the_app_was_restarted()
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
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // When
    ensure_region_ready(&provider, &restarted_context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_role", "create_vpc"]);
    Ok(())
}

#[tokio::test]
async fn still_tracks_the_spawned_server_when_the_app_was_restarted()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // Then
    assert_eq!(
        restarted_context
            .ledger
            .list_running_entries()
            .iter()
            .map(|entry| entry.instance_id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn connects_to_a_server_spawned_before_the_app_was_restarted()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // When
    connect(&restarted_context, build_connect_target()).await?;

    // Then
    assert_eq!(
        daemon.status(),
        VpnStatus {
            state: TunnelState::Connected,
            instance: Some(build_connected_instance()),
            ..VpnStatus::disconnected()
        }
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_auto_terminate_settings_when_the_app_was_restarted()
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
    context
        .settings
        .save_auto_terminate_settings(AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 45,
            auto_terminate_unit: DurationUnit::Minutes,
        });

    // When
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // Then
    assert_eq!(
        restarted_context.settings.load_auto_terminate_settings(),
        AutoTerminateSettings {
            auto_terminate_enabled: true,
            auto_terminate_threshold_minutes: 45,
            auto_terminate_unit: DurationUnit::Minutes,
        }
    );
    Ok(())
}
