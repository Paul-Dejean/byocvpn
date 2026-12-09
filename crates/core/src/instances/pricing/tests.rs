mod lookup;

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
