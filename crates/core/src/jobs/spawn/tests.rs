mod job;
mod region_preparation;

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
