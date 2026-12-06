use pretty_assertions::assert_eq;

use super::*;

#[test]
fn carries_no_market_options_when_the_server_is_on_demand() {
    // When
    let market_options = build_market_options(CapacityMode::OnDemand);

    // Then
    assert_eq!(market_options, None);
}

#[test]
fn requests_a_one_time_spot_server_terminated_on_interruption_when_the_server_is_spot() {
    // When
    let market_options = build_market_options(CapacityMode::Spot);

    // Then
    assert_eq!(
        market_options,
        Some(
            InstanceMarketOptionsRequest::builder()
                .market_type(MarketType::Spot)
                .spot_options(
                    SpotMarketOptions::builder()
                        .spot_instance_type(SpotInstanceType::OneTime)
                        .instance_interruption_behavior(InstanceInterruptionBehavior::Terminate)
                        .build()
                )
                .build()
        )
    );
}

#[test]
fn reads_spot_when_the_listed_instance_has_the_spot_lifecycle() {
    // Given
    let instance = Instance::builder()
        .instance_lifecycle(InstanceLifecycleType::Spot)
        .build();

    // When
    let capacity_mode = read_capacity_mode(&instance);

    // Then
    assert_eq!(capacity_mode, CapacityMode::Spot);
}

#[test]
fn reads_on_demand_when_the_listed_instance_has_no_lifecycle() {
    // Given
    let instance = Instance::builder().build();

    // When
    let capacity_mode = read_capacity_mode(&instance);

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}
