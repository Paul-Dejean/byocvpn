use pretty_assertions::assert_eq;

use super::*;

#[test]
fn keeps_the_default_scheduling_when_the_server_is_on_demand() {
    // When
    let scheduling = build_scheduling(CapacityMode::OnDemand);

    // Then
    assert_eq!(scheduling, None);
}

#[test]
fn deletes_the_server_on_reclaim_and_never_restarts_it_when_the_server_is_spot() {
    // When
    let scheduling = build_scheduling(CapacityMode::Spot);

    // Then
    assert_eq!(
        scheduling,
        Some(
            Scheduling::new()
                .set_provisioning_model(ProvisioningModel::Spot)
                .set_instance_termination_action(InstanceTerminationAction::Delete)
                .set_on_host_maintenance(OnHostMaintenance::Terminate)
                .set_automatic_restart(false)
        )
    );
}

#[test]
fn reads_spot_when_the_listed_instance_has_the_spot_provisioning_model() {
    // Given
    let instance = Instance::new()
        .set_scheduling(Scheduling::new().set_provisioning_model(ProvisioningModel::Spot));

    // When
    let capacity_mode = read_capacity_mode(&instance);

    // Then
    assert_eq!(capacity_mode, CapacityMode::Spot);
}

#[test]
fn reads_on_demand_when_the_listed_instance_has_no_scheduling() {
    // Given
    let instance = Instance::new();

    // When
    let capacity_mode = read_capacity_mode(&instance);

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}
