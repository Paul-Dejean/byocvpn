use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;
use crate::{
    cloud_provider::CloudProviderName,
    test_support::{
        ProviderOperation, RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory,
        TestReadinessProbe,
    },
};

#[tokio::test]
async fn provisions_the_account_then_enables_the_region_when_neither_is_done()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_role", "create_vpc"]);
    Ok(())
}

#[tokio::test]
async fn only_enables_the_region_when_the_account_is_already_provisioned()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context
        .provider_flags
        .mark_provisioned(&CloudProviderName::Aws);

    // When
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_vpc"]);
    Ok(())
}

#[tokio::test]
async fn runs_nothing_when_the_account_and_the_region_are_already_prepared()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context
        .provider_flags
        .mark_provisioned(&CloudProviderName::Aws);
    context
        .provider_flags
        .mark_region_enabled(&CloudProviderName::Aws, "eu-west-3");

    // When
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn enables_the_region_when_only_another_region_is_enabled() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();
    context
        .provider_flags
        .mark_provisioned(&CloudProviderName::Aws);
    context
        .provider_flags
        .mark_region_enabled(&CloudProviderName::Aws, "us-east-1");

    // When
    ensure_region_ready(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_vpc"]);
    Ok(())
}

#[tokio::test]
async fn leaves_the_region_untouched_when_the_account_cannot_be_provisioned()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role"])
        .with_enable_region_steps(&["create_vpc"])
        .failing(
            ProviderOperation::Step("create_role".to_string()),
            "access denied",
        );
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    drop(ensure_region_ready(&provider, &context, "eu-west-3", &observer).await);

    // Then
    assert_eq!(provider.steps_run(), Vec::<String>::new());
    Ok(())
}
