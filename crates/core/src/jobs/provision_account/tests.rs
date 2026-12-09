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
async fn marks_the_account_as_provisioned_when_every_step_succeeds()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_provision_account_job(&provider, &context, &observer).await?;

    // Then
    assert_eq!(
        context
            .provider_flags
            .is_provisioned(&CloudProviderName::Aws),
        true
    );
    Ok(())
}

#[tokio::test]
async fn runs_the_steps_of_the_provider_in_order() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_provision_account_job(&provider, &context, &observer).await?;

    // Then
    assert_eq!(provider.steps_run(), ["create_role", "attach_policy"]);
    Ok(())
}

#[tokio::test]
async fn reports_each_step_and_the_completion_to_the_host() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"]);
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(TestDaemonClient::new()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    let observer = RecordingObserver::new();

    // When
    run_provision_account_job(&provider, &context, &observer).await?;

    // Then
    assert_eq!(
        observer.events(),
        [
            ObservedEvent::JobStarted,
            ObservedEvent::StepChanged {
                step_id: "create_role".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "create_role".to_string(),
                status: JobStepStatus::Completed,
            },
            ObservedEvent::StepChanged {
                step_id: "attach_policy".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "attach_policy".to_string(),
                status: JobStepStatus::Completed,
            },
            ObservedEvent::JobCompleted,
        ]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_the_account_unprovisioned_when_a_step_fails() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"])
        .failing(
            ProviderOperation::Step("attach_policy".to_string()),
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
    drop(run_provision_account_job(&provider, &context, &observer).await);

    // Then
    assert_eq!(
        context
            .provider_flags
            .is_provisioned(&CloudProviderName::Aws),
        false
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_error_of_the_step_when_a_step_fails() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"])
        .failing(
            ProviderOperation::Step("attach_policy".to_string()),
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
    let message = run_provision_account_job(&provider, &context, &observer)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "access denied");
    Ok(())
}

#[tokio::test]
async fn reports_the_failed_step_and_the_failure_to_the_host() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_provision_account_steps(&["create_role", "attach_policy"])
        .failing(
            ProviderOperation::Step("attach_policy".to_string()),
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
    drop(run_provision_account_job(&provider, &context, &observer).await);

    // Then
    assert_eq!(
        observer.events(),
        [
            ObservedEvent::JobStarted,
            ObservedEvent::StepChanged {
                step_id: "create_role".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "create_role".to_string(),
                status: JobStepStatus::Completed,
            },
            ObservedEvent::StepChanged {
                step_id: "attach_policy".to_string(),
                status: JobStepStatus::Running,
            },
            ObservedEvent::StepChanged {
                step_id: "attach_policy".to_string(),
                status: JobStepStatus::Failed,
            },
            ObservedEvent::JobFailed {
                message: "access denied".to_string(),
            },
        ]
    );
    Ok(())
}
