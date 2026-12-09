use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;
use crate::{
    cloud_provider::CloudProviderName,
    jobs::JobStepStatus,
    test_support::{
        ObservedEvent, ProviderOperation, RecordingObserver, TestDaemonClient, TestProvider,
        TestProviderFactory, TestReadinessProbe,
    },
};

#[tokio::test]
async fn marks_the_region_as_enabled_when_every_step_succeeds() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_enable_region_job(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(
        context
            .provider_flags
            .is_region_enabled(&CloudProviderName::Aws, "eu-west-3"),
        true
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_other_regions_disabled_when_a_region_is_enabled()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_enable_region_job(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(
        context
            .provider_flags
            .is_region_enabled(&CloudProviderName::Aws, "us-east-1"),
        false
    );
    Ok(())
}

#[tokio::test]
async fn runs_the_steps_of_the_provider_in_order() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_enable_region_job(&provider, &context, "eu-west-3", &observer).await?;

    // Then
    assert_eq!(
        provider.steps_run(),
        ["create_vpc", "create_security_group"]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_region_disabled_when_a_step_fails() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"])
        .failing(
            ProviderOperation::Step("create_security_group".to_string()),
            "vpc limit exceeded",
        );
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    drop(run_enable_region_job(&provider, &context, "eu-west-3", &observer).await);

    // Then
    assert_eq!(
        context
            .provider_flags
            .is_region_enabled(&CloudProviderName::Aws, "eu-west-3"),
        false
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_error_of_the_step_when_a_step_fails() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"])
        .failing(
            ProviderOperation::Step("create_security_group".to_string()),
            "vpc limit exceeded",
        );
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    let message = run_enable_region_job(&provider, &context, "eu-west-3", &observer)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "vpc limit exceeded");
    Ok(())
}

#[tokio::test]
async fn reports_the_failed_step_and_the_failure_to_the_host() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_enable_region_steps(&["create_vpc", "create_security_group"])
        .failing(
            ProviderOperation::Step("create_security_group".to_string()),
            "vpc limit exceeded",
        );
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    drop(run_enable_region_job(&provider, &context, "eu-west-3", &observer).await);

    // Then
    assert_eq!(
        observer.events(),
        [
            ObservedEvent::JobStarted,
            ObservedEvent::StepChanged {
                step_id: "create_vpc".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "create_vpc".to_string(),
                status: JobStepStatus::Completed,
            },
            ObservedEvent::StepChanged {
                step_id: "create_security_group".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "create_security_group".to_string(),
                status: JobStepStatus::Failed,
            },
            ObservedEvent::JobFailed {
                message: "vpc limit exceeded".to_string(),
            },
        ]
    );
    Ok(())
}
