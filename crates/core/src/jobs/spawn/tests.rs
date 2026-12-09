use pretty_assertions::assert_eq;

use super::*;

#[test]
fn attempts_spot_when_spot_is_requested_and_the_provider_offers_it() {
    // When
    let capacity_mode = resolve_capacity_mode(CapacityMode::Spot, true);

    // Then
    assert_eq!(capacity_mode, CapacityMode::Spot);
}

#[test]
fn falls_back_to_on_demand_when_spot_is_requested_and_the_provider_lacks_it() {
    // When
    let capacity_mode = resolve_capacity_mode(CapacityMode::Spot, false);

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}

#[test]
fn stays_on_demand_when_on_demand_is_requested_and_the_provider_offers_spot() {
    // When
    let capacity_mode = resolve_capacity_mode(CapacityMode::OnDemand, true);

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}

mod job {
    use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};
    #[cfg(unix)]
    use std::{fs::metadata, os::unix::fs::PermissionsExt};

    use pretty_assertions::assert_eq;
    use tempfile::tempdir;

    use super::*;
    use crate::{
        cloud_provider::{CloudProviderName, PricingInfo},
        instances::connectivity::ProbeStatus,
        jobs::registry::SpawnJobStatus,
        test_support::{
            ObservedEvent, ProviderOperation, RecordingObserver, SpawnRequest, TestDaemonClient,
            TestProvider, TestProviderFactory, TestReadinessProbe,
        },
        wireguard_config::parse_wireguard_config,
    };

    #[tokio::test]
    async fn returns_the_launched_instance_as_running_when_every_step_succeeds()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        let instance = run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            (instance.id, instance.state),
            ("i-0123456789abcdef0".to_string(), InstanceState::Running)
        );
        Ok(())
    }

    #[tokio::test]
    async fn launches_the_instance_in_the_requested_region() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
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
    async fn runs_the_steps_of_the_provider_that_core_does_not_own()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(provider.steps_run(), ["security_group"]);
        Ok(())
    }

    #[tokio::test]
    async fn records_the_launched_server_in_the_ledger() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(context.ledger.contains_entry("i-0123456789abcdef0"), true);
        Ok(())
    }

    #[tokio::test]
    async fn records_the_price_of_the_server_in_the_ledger() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .with_pricing(PricingInfo {
                hourly_rate: 0.0118,
                ip_hourly_rate: 0.005,
                egress_rate_per_gb: 0.09,
                storage_gb: 8.0,
                storage_rate_per_gb_month: 0.08,
            });
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            context
                .ledger
                .running_entries()
                .first()
                .and_then(|entry| entry.pricing),
            Some(PricingInfo {
                hourly_rate: 0.0118,
                ip_hourly_rate: 0.005,
                egress_rate_per_gb: 0.09,
                storage_gb: 8.0,
                storage_rate_per_gb_month: 0.08,
            })
        );
        Ok(())
    }

    #[tokio::test]
    async fn records_the_server_without_a_price_when_the_price_cannot_be_fetched()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(ProviderOperation::FetchPricing, "pricing api unavailable");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(context.ledger.contains_entry("i-0123456789abcdef0"), true);
        Ok(())
    }

    #[tokio::test]
    async fn marks_the_setup_as_complete_in_the_ledger_when_the_job_completes()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            context
                .ledger
                .running_entries()
                .first()
                .map(|entry| entry.setup_complete),
            Some(true)
        );
        Ok(())
    }

    #[tokio::test]
    async fn saves_a_client_config_that_points_at_the_launched_server()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        let saved_config = parse_wireguard_config(
            &directory
                .path()
                .join("configs/aws-eu-west-3-i-0123456789abcdef0.conf")
                .to_string_lossy(),
        )
        .await?;
        assert_eq!(saved_config.server_endpoint, "203.0.113.10:51820".parse()?);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn saves_the_client_config_readable_by_its_owner_only() -> StdResult<(), Box<dyn StdError>>
    {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            metadata(
                directory
                    .path()
                    .join("configs/aws-eu-west-3-i-0123456789abcdef0.conf")
            )?
            .permissions()
            .mode()
                & 0o777,
            0o600
        );
        Ok(())
    }

    #[tokio::test]
    async fn removes_the_job_from_the_registry_when_it_completes()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(context.spawn_jobs.list().len(), 0);
        Ok(())
    }

    #[tokio::test]
    async fn reports_each_step_the_launch_and_the_completion_to_the_host()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::OnDemand,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            observer.events(),
            [
                ObservedEvent::JobStarted,
                ObservedEvent::StepChanged {
                    step_id: "security_group".to_string(),
                    status: JobStepStatus::Running,
                },
                ObservedEvent::StepChanged {
                    step_id: "security_group".to_string(),
                    status: JobStepStatus::Completed,
                },
                ObservedEvent::StepChanged {
                    step_id: "launch".to_string(),
                    status: JobStepStatus::Running,
                },
                ObservedEvent::StepChanged {
                    step_id: "launch".to_string(),
                    status: JobStepStatus::Completed,
                },
                ObservedEvent::InstanceLaunched {
                    instance_id: "i-0123456789abcdef0".to_string(),
                },
                ObservedEvent::StepChanged {
                    step_id: "wireguard_ready".to_string(),
                    status: JobStepStatus::Running,
                },
                ObservedEvent::StepChanged {
                    step_id: "wireguard_ready".to_string(),
                    status: JobStepStatus::Completed,
                },
                ObservedEvent::JobCompleted,
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn requests_a_spot_server_when_spot_is_requested_and_offered()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .with_spot_support();
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::Spot,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(
            provider.spawn_requests(),
            [SpawnRequest {
                region: "eu-west-3".to_string(),
                capacity_mode: CapacityMode::Spot,
            }]
        );
        Ok(())
    }

    #[tokio::test]
    async fn requests_a_regular_server_when_spot_is_requested_but_not_offered()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::Spot,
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
    async fn launches_a_regular_server_when_the_spot_server_cannot_be_launched()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .with_spot_support()
            .failing(ProviderOperation::SpawnSpotInstance, "no spot capacity");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        let instance = run_spawn_job(
            &provider,
            &context,
            "eu-west-3",
            CapacityMode::Spot,
            &observer,
        )
        .await?;

        // Then
        assert_eq!(instance.capacity_mode, CapacityMode::OnDemand);
        Ok(())
    }

    #[tokio::test]
    async fn fails_with_the_error_of_the_provider_when_the_server_cannot_be_launched()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(ProviderOperation::SpawnInstance, "instance limit exceeded");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
        let message = run_spawn_job(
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
        assert_eq!(message, "instance limit exceeded");
        Ok(())
    }

    #[tokio::test]
    async fn records_nothing_in_the_ledger_when_the_server_cannot_be_launched()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(ProviderOperation::SpawnInstance, "instance limit exceeded");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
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

        // Then
        assert_eq!(context.ledger.all_entries(), []);
        Ok(())
    }

    #[tokio::test]
    async fn keeps_the_job_in_the_registry_as_failed_when_the_server_cannot_be_launched()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(ProviderOperation::SpawnInstance, "instance limit exceeded");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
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

        // Then
        assert_eq!(
            context.spawn_jobs.list().first().map(|job| job.status),
            Some(SpawnJobStatus::Failed)
        );
        Ok(())
    }

    #[tokio::test]
    async fn launches_nothing_when_an_earlier_step_fails() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(
                ProviderOperation::Step("security_group".to_string()),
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

        // Then
        assert_eq!(provider.instances(), []);
        Ok(())
    }

    #[tokio::test]
    async fn fails_with_the_reason_when_the_server_reports_a_failed_setup()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new().with_status(
                "203.0.113.10",
                ProbeStatus::Error("wg-quick failed".to_string()),
            )),
        )?;
        let observer = RecordingObserver::new();

        // When
        let message = run_spawn_job(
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
        assert_eq!(message, "instance readiness probe failed: wg-quick failed");
        Ok(())
    }

    #[tokio::test]
    async fn keeps_the_server_in_the_ledger_when_its_setup_fails()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new().with_status(
                "203.0.113.10",
                ProbeStatus::Error("wg-quick failed".to_string()),
            )),
        )?;
        let observer = RecordingObserver::new();

        // When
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

        // Then
        assert_eq!(context.ledger.contains_entry("i-0123456789abcdef0"), true);
        Ok(())
    }

    #[tokio::test]
    async fn keeps_the_server_at_the_provider_when_its_setup_fails()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&[
            "security_group",
            "launch",
            "wireguard_ready",
        ]);
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new().with_status(
                "203.0.113.10",
                ProbeStatus::Error("wg-quick failed".to_string()),
            )),
        )?;
        let observer = RecordingObserver::new();

        // When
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

        // Then
        assert_eq!(provider.instances().len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn reports_the_failed_step_and_the_failure_to_the_host()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .with_spawn_steps(&["security_group", "launch", "wireguard_ready"])
            .failing(ProviderOperation::SpawnInstance, "instance limit exceeded");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        let observer = RecordingObserver::new();

        // When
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

        // Then
        assert_eq!(
            observer.events(),
            [
                ObservedEvent::JobStarted,
                ObservedEvent::StepChanged {
                    step_id: "security_group".to_string(),
                    status: JobStepStatus::Running,
                },
                ObservedEvent::StepChanged {
                    step_id: "security_group".to_string(),
                    status: JobStepStatus::Completed,
                },
                ObservedEvent::StepChanged {
                    step_id: "launch".to_string(),
                    status: JobStepStatus::Running,
                },
                ObservedEvent::StepChanged {
                    step_id: "launch".to_string(),
                    status: JobStepStatus::Failed,
                },
                ObservedEvent::JobFailed {
                    message: "instance limit exceeded".to_string(),
                },
            ]
        );
        Ok(())
    }
}
