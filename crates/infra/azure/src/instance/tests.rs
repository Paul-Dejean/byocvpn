use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;
use serde_json::{json, to_value};

use super::*;
use crate::image::ImageArchitecture;

fn build_launch_spec(capacity_mode: CapacityMode) -> VmLaunchSpec<'static> {
    VmLaunchSpec {
        location: "westeurope",
        vm_name: "byocvpn-test",
        nic_id: "/subscriptions/test/networkInterfaces/byocvpn-test-nic",
        custom_data: "",
        admin_password: "",
        spawn_id: "spawn-1",
        capacity_mode,
        managed_tags: HashMap::from([("created-by".to_string(), "byocvpn".to_string())]),
    }
}

#[test]
fn requests_a_regular_vm_on_the_x64_image_when_the_server_is_on_demand()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let launch_spec = build_launch_spec(CapacityMode::OnDemand);
    let vm_size = VmSize {
        name: "Standard_B1s".to_string(),
        architecture: ImageArchitecture::X64,
    };

    // When
    let request = to_value(build_vm_request(&launch_spec, &vm_size))?;

    // Then
    assert_eq!(
        request,
        json!({
            "location": "westeurope",
            "tags": { "created-by": "byocvpn", "byocvpn-spawn-id": "spawn-1" },
            "properties": {
                "hardwareProfile": { "vmSize": "Standard_B1s" },
                "storageProfile": {
                    "imageReference": {
                        "publisher": "Canonical",
                        "offer": "0001-com-ubuntu-server-jammy",
                        "sku": "22_04-lts-gen2",
                        "version": "latest"
                    },
                    "osDisk": {
                        "createOption": "FromImage",
                        "deleteOption": "Delete",
                        "diskSizeGb": 30
                    }
                },
                "osProfile": {
                    "computerName": "byocvpn-test",
                    "adminUsername": "azureuser",
                    "adminPassword": "",
                    "customData": "",
                    "linuxConfiguration": {
                        "disablePasswordAuthentication": false,
                        "provisionVmAgent": true
                    }
                },
                "networkProfile": {
                    "networkInterfaces": [{ "id": "/subscriptions/test/networkInterfaces/byocvpn-test-nic" }]
                }
            }
        })
    );
    Ok(())
}

#[test]
fn requests_a_spot_vm_deleted_on_eviction_with_its_network_interface_when_the_server_is_spot()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let launch_spec = build_launch_spec(CapacityMode::Spot);
    let vm_size = VmSize {
        name: "Standard_B2ats_v2".to_string(),
        architecture: ImageArchitecture::X64,
    };

    // When
    let request = to_value(build_vm_request(&launch_spec, &vm_size))?;

    // Then
    assert_eq!(
        request,
        json!({
            "location": "westeurope",
            "tags": { "created-by": "byocvpn", "byocvpn-spawn-id": "spawn-1" },
            "properties": {
                "priority": "Spot",
                "evictionPolicy": "Delete",
                "billingProfile": { "maxPrice": -1.0 },
                "hardwareProfile": { "vmSize": "Standard_B2ats_v2" },
                "storageProfile": {
                    "imageReference": {
                        "publisher": "Canonical",
                        "offer": "0001-com-ubuntu-server-jammy",
                        "sku": "22_04-lts-gen2",
                        "version": "latest"
                    },
                    "osDisk": {
                        "createOption": "FromImage",
                        "deleteOption": "Delete",
                        "diskSizeGb": 30
                    }
                },
                "osProfile": {
                    "computerName": "byocvpn-test",
                    "adminUsername": "azureuser",
                    "adminPassword": "",
                    "customData": "",
                    "linuxConfiguration": {
                        "disablePasswordAuthentication": false,
                        "provisionVmAgent": true
                    }
                },
                "networkProfile": {
                    "networkInterfaces": [{ "id": "/subscriptions/test/networkInterfaces/byocvpn-test-nic", "properties": { "deleteOption": "Delete" } }]
                }
            }
        })
    );
    Ok(())
}

#[test]
fn boots_the_arm_image_when_the_size_is_arm() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let launch_spec = build_launch_spec(CapacityMode::OnDemand);
    let vm_size = VmSize {
        name: "Standard_B2pts_v2".to_string(),
        architecture: ImageArchitecture::Arm64,
    };

    // When
    let request = to_value(build_vm_request(&launch_spec, &vm_size))?;

    // Then
    assert_eq!(
        request.pointer("/properties/storageProfile/imageReference"),
        Some(&json!({
            "publisher": "Canonical",
            "offer": "0001-com-ubuntu-server-jammy",
            "sku": "22_04-lts-arm64",
            "version": "latest"
        }))
    );
    Ok(())
}

#[test]
fn reads_spot_when_the_listed_vm_has_the_spot_priority() {
    // When
    let capacity_mode = read_capacity_mode(Some("Spot"));

    // Then
    assert_eq!(capacity_mode, CapacityMode::Spot);
}

#[test]
fn reads_on_demand_when_the_listed_vm_has_the_regular_priority() {
    // When
    let capacity_mode = read_capacity_mode(Some("Regular"));

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}

#[test]
fn reads_on_demand_when_the_listed_vm_has_no_priority() {
    // When
    let capacity_mode = read_capacity_mode(None);

    // Then
    assert_eq!(capacity_mode, CapacityMode::OnDemand);
}
