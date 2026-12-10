use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProviderName, PricingInfo},
    instances::{pricing::list_ledger_entries_with_pricing, terminate_instance},
    jobs::spawn::run_spawn_job,
    test_support::{
        ProviderOperation, RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory,
        TestReadinessProbe,
    },
};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::open_context;

#[tokio::test]
async fn shows_the_price_of_a_server_in_the_history_when_it_was_spawned()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_spawn_steps(&["launch"])
        .with_pricing(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        });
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
    let history = list_ledger_entries_with_pricing(&context).await;

    // Then
    assert_eq!(
        history
            .iter()
            .map(|entry| entry.pricing)
            .collect::<Vec<Option<PricingInfo>>>(),
        [Some(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        })]
    );
    Ok(())
}

#[tokio::test]
async fn still_shows_the_server_in_the_history_when_it_was_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_spawn_steps(&["launch"])
        .with_pricing(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        });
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
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // When
    let history = list_ledger_entries_with_pricing(&context).await;

    // Then
    assert_eq!(
        history
            .iter()
            .map(|entry| (entry.instance_id.as_str(), entry.terminated_at.is_some()))
            .collect::<Vec<(&str, bool)>>(),
        [("i-0123456789abcdef0", true)]
    );
    Ok(())
}

#[tokio::test]
async fn shows_the_price_in_the_history_when_it_could_only_be_fetched_after_the_spawn()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_spawn_steps(&["launch"])
        .with_pricing(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        })
        .failing(ProviderOperation::FetchPricing, "pricing api unavailable");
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
    let recovered_provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
        hourly_rate: 0.0118,
        ip_hourly_rate: 0.005,
        egress_rate_per_gb: 0.09,
        storage_gb: 8.0,
        storage_rate_per_gb_month: 0.08,
    });
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&recovered_provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // When
    let history = list_ledger_entries_with_pricing(&restarted_context).await;

    // Then
    assert_eq!(
        history
            .iter()
            .map(|entry| entry.pricing)
            .collect::<Vec<Option<PricingInfo>>>(),
        [Some(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        })]
    );
    Ok(())
}

#[tokio::test]
async fn records_the_price_in_the_ledger_when_it_could_only_be_fetched_after_the_spawn()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws)
        .with_spawn_steps(&["launch"])
        .with_pricing(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        })
        .failing(ProviderOperation::FetchPricing, "pricing api unavailable");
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
    let recovered_provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
        hourly_rate: 0.0118,
        ip_hourly_rate: 0.005,
        egress_rate_per_gb: 0.09,
        storage_gb: 8.0,
        storage_rate_per_gb_month: 0.08,
    });
    drop(context);
    let restarted_context = open_context(
        directory.path(),
        TestProviderFactory::new().with_provider(&recovered_provider),
        &daemon,
        TestReadinessProbe::new(),
    )?;

    // When
    list_ledger_entries_with_pricing(&restarted_context).await;

    // Then
    assert_eq!(
        restarted_context
            .ledger
            .list_all_entries()
            .iter()
            .map(|entry| entry.pricing)
            .collect::<Vec<Option<PricingInfo>>>(),
        [Some(PricingInfo {
            hourly_rate: 0.0118,
            ip_hourly_rate: 0.005,
            egress_rate_per_gb: 0.09,
            storage_gb: 8.0,
            storage_rate_per_gb_month: 0.08,
        })]
    );
    Ok(())
}
