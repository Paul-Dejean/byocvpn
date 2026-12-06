use pretty_assertions::assert_eq;

use super::*;

#[test]
fn cache_key_has_no_capacity_suffix_when_the_price_is_on_demand() {
    // When
    let cache_key = build_cache_key(
        CloudProviderName::Aws,
        "eu-west-3",
        "t3.micro",
        CapacityMode::OnDemand,
    );

    // Then
    assert_eq!(cache_key, "aws/eu-west-3/t3.micro");
}

#[test]
fn cache_key_ends_with_spot_when_the_price_is_a_spot_price() {
    // When
    let cache_key = build_cache_key(
        CloudProviderName::Gcp,
        "europe-west9",
        "e2-micro",
        CapacityMode::Spot,
    );

    // Then
    assert_eq!(cache_key, "gcp/europe-west9/e2-micro/spot");
}

#[test]
fn cached_price_expires_after_a_week_when_it_is_on_demand() {
    // When
    let max_age = select_cache_max_age(CapacityMode::OnDemand);

    // Then
    assert_eq!(max_age, SignedDuration::from_hours(168));
}

#[test]
fn cached_price_expires_after_an_hour_when_it_is_a_spot_price() {
    // When
    let max_age = select_cache_max_age(CapacityMode::Spot);

    // Then
    assert_eq!(max_age, SignedDuration::from_hours(1));
}

mod lookup {
    use std::{error::Error as StdError, result::Result as StdResult, sync::Arc};

    use pretty_assertions::assert_eq;
    use tempfile::tempdir;

    use super::*;
    use crate::test_support::{
        ProviderOperation, TestDaemonClient, TestProvider, TestProviderFactory, TestReadinessProbe,
        build_ledger_entry,
    };

    #[tokio::test]
    async fn returns_the_price_of_the_provider_when_none_is_cached()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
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

        // When
        let pricing = resolve_instance_pricing(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "t3.micro",
            CapacityMode::OnDemand,
        )
        .await?;

        // Then
        assert_eq!(
            pricing,
            PricingInfo {
                hourly_rate: 0.0118,
                ip_hourly_rate: 0.005,
                egress_rate_per_gb: 0.09,
                storage_gb: 8.0,
                storage_rate_per_gb_month: 0.08,
            }
        );
        Ok(())
    }

    #[tokio::test]
    async fn asks_the_provider_once_when_the_same_price_is_requested_twice()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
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
        resolve_instance_pricing(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "t3.micro",
            CapacityMode::OnDemand,
        )
        .await?;

        // When
        resolve_instance_pricing(
            &context,
            CloudProviderName::Aws,
            "eu-west-3",
            "t3.micro",
            CapacityMode::OnDemand,
        )
        .await?;

        // Then
        assert_eq!(provider.pricing_lookup_count(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn fills_in_the_price_when_a_ledger_entry_has_none() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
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
        context.ledger.insert_entry(build_ledger_entry());

        // When
        let entries = list_ledger_entries_with_pricing(&context).await;

        // Then
        assert_eq!(
            entries,
            [LedgerEntry {
                pricing: Some(PricingInfo {
                    hourly_rate: 0.0118,
                    ip_hourly_rate: 0.005,
                    egress_rate_per_gb: 0.09,
                    storage_gb: 8.0,
                    storage_rate_per_gb_month: 0.08,
                }),
                ..build_ledger_entry()
            }]
        );
        Ok(())
    }

    #[tokio::test]
    async fn saves_the_price_it_filled_in_to_the_ledger() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws).with_pricing(PricingInfo {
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
        context.ledger.insert_entry(build_ledger_entry());

        // When
        list_ledger_entries_with_pricing(&context).await;

        // Then
        assert_eq!(
            context.ledger.all_entries(),
            [LedgerEntry {
                pricing: Some(PricingInfo {
                    hourly_rate: 0.0118,
                    ip_hourly_rate: 0.005,
                    egress_rate_per_gb: 0.09,
                    storage_gb: 8.0,
                    storage_rate_per_gb_month: 0.08,
                }),
                ..build_ledger_entry()
            }]
        );
        Ok(())
    }

    #[tokio::test]
    async fn lists_the_entry_without_a_price_when_the_provider_cannot_give_one()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .failing(ProviderOperation::FetchPricing, "pricing api unavailable");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        context.ledger.insert_entry(build_ledger_entry());

        // When
        let entries = list_ledger_entries_with_pricing(&context).await;

        // Then
        assert_eq!(entries, [build_ledger_entry()]);
        Ok(())
    }

    #[tokio::test]
    async fn does_not_ask_the_provider_again_when_it_has_just_failed()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let directory = tempdir()?;
        let provider = TestProvider::new(CloudProviderName::Aws)
            .failing(ProviderOperation::FetchPricing, "pricing api unavailable");
        let context = AppContext::open_in(
            directory.path().to_path_buf(),
            Arc::new(TestProviderFactory::new().with_provider(&provider)),
            Arc::new(TestDaemonClient::new()),
            Arc::new(TestReadinessProbe::new()),
        )?;
        context.ledger.insert_entry(build_ledger_entry());
        list_ledger_entries_with_pricing(&context).await;

        // When
        list_ledger_entries_with_pricing(&context).await;

        // Then
        assert_eq!(provider.pricing_lookup_count(), 1);
        Ok(())
    }
}
