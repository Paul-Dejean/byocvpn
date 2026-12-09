use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;
use crate::{
    cloud_provider::CloudProviderName,
    test_support::{
        ProviderOperation, RecordingObserver, SpawnRequest, TestDaemonClient, TestProvider,
        TestProviderFactory, TestReadinessProbe,
    },
};

#[tokio::test]
async fn provisions_the_account_and_enables_the_region_before_the_spawn_steps_when_neither_is_done()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["security_group", "launch", "wireguard_ready"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    prepare_region_and_spawn(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // Then
    assert_eq!(
        provider.steps_run(),
        ["create_role", "create_vpc", "security_group"]
    );
    Ok(())
}

#[tokio::test]
async fn launches_the_instance_in_the_region_once_it_is_ready() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    prepare_region_and_spawn(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // Then
    assert_eq!(
        provider.spawn_requests(),
        [SpawnRequest {
            region: "eu-west-3".to_string(),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn launches_nothing_when_the_region_cannot_be_enabled() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc"])
        .with_spawn_steps(&["launch", "wireguard_ready"])
        .failing(
            ProviderOperation::Step("create_vpc".to_string()),
            "vpc limit reached",
        );
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    let message = prepare_region_and_spawn(
        &provider,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        (message.as_str(), provider.spawn_requests()),
        ("vpc limit reached", Vec::new())
    );
    Ok(())
}
