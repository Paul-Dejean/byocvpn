use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProviderName, InstanceState},
    daemon::session::{connect, disconnect},
    instances::{connectivity::ProbeStatus, list_instances, terminate_instance},
    jobs::{region_preparation::ensure_region_ready, spawn::run_spawn_job},
    test_support::{
        RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory, TestReadinessProbe,
    },
    tunnel::{ConnectedInstance, TunnelState, VpnStatus},
};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{build_connect_target, open_context};

#[tokio::test]
async fn lists_the_new_server_as_running_when_a_new_user_prepares_a_region_and_spawns()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing
            .instances
            .iter()
            .map(|instance| (instance.id.as_str(), instance.state))
            .collect::<Vec<(&str, InstanceState)>>(),
        [("i-0123456789abcdef0", InstanceState::Running)]
    );
    Ok(())
}

#[tokio::test]
async fn is_connected_to_the_new_server_when_the_user_connects_with_the_config_spawn_saved()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    connect(&context, build_connect_target()).await?;

    // Then
    assert_eq!(
        daemon.status(),
        VpnStatus {
            state: TunnelState::Connected,
            instance: Some(ConnectedInstance {
                instance_id: "i-0123456789abcdef0".to_string(),
                public_ip_v4: Some("203.0.113.10".to_string()),
                public_ip_v6: None,
                region: "eu-west-3".to_string(),
                provider: CloudProviderName::Aws,
            }),
            metrics: None,
            connected_at: None,
            connection_error: None,
        }
    );
    Ok(())
}

#[tokio::test]
async fn is_disconnected_when_the_user_disconnects_from_the_server_they_spawned()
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
    disconnect(context.daemon_client.as_ref()).await?;

    // Then
    assert_eq!(daemon.status(), VpnStatus::disconnected());
    Ok(())
}

#[tokio::test]
async fn leaves_no_server_at_the_provider_when_the_user_terminates_while_connected()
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
async fn leaves_the_vpn_disconnected_when_the_user_terminates_while_connected()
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
async fn leaves_no_open_ledger_entry_when_the_user_terminates_the_server_they_spawned()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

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
async fn prepares_the_account_and_the_region_once_when_the_user_spawns_a_second_server()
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
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;
    run_spawn_job(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_role", "create_vpc"]);
    Ok(())
}

#[tokio::test]
async fn lists_the_server_in_error_when_its_setup_failed_during_spawn()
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
        TestReadinessProbe::new().with_status(
            "203.0.113.10",
            ProbeStatus::Error("wg-quick failed".to_string()),
        ),
    )?;
    let observer = RecordingObserver::new();
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;
    drop(
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await,
    );

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing
            .instances
            .iter()
            .map(|instance| (instance.id.as_str(), instance.state))
            .collect::<Vec<(&str, InstanceState)>>(),
        [("i-0123456789abcdef0", InstanceState::Error)]
    );
    Ok(())
}

#[tokio::test]
async fn can_terminate_the_server_when_its_setup_failed_during_spawn()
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
        TestReadinessProbe::new().with_status(
            "203.0.113.10",
            ProbeStatus::Error("wg-quick failed".to_string()),
        ),
    )?;
    let observer = RecordingObserver::new();
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;
    drop(
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await,
    );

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
