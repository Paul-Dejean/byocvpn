use byocvpn_core::managed_resources::build_managed_tags;
mod vm_network;
mod vm_sizes;

use std::collections::HashMap;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use byocvpn_core::{
    cloud_provider::{
        CapacityMode, CloudProviderName, InstanceInfo, InstanceState, SpawnInstanceParams,
    },
    managed_resources::{
        MANAGED_BY_TAG_KEY, MANAGED_BY_TAG_VALUE, RESOURCE_NAME_PREFIX, SPAWN_ID_TAG_KEY,
    },
    server_startup::{PackageManager, generate_server_startup_script},
};
use futures::future::try_join_all;
use jiff::Timestamp;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::{
    arm_resource::{
        API_VERSION_COMPUTE, ArmResource, IpVersion, build_resource_group_name,
        extract_resource_group_from_id,
    },
    client::AzureClient,
    error::{AzureError, Result},
    image::build_image_reference,
    instance::{
        vm_network::{
            NetworkLifetime, NicSpec, PublicIpAddresses, build_deletable_reference,
            cleanup_vm_resources, create_nic, ensure_public_ip, get_public_ip_address,
            list_public_ip_addresses,
        },
        vm_sizes::{VmSize, rank_vm_sizes},
    },
    models::{
        BillingProfile, HardwareProfile, LinuxConfiguration, NetworkProfile, OsDisk, OsProfile,
        StorageProfile, VmListResponse, VmProperties, VmRequest, VmResponse,
    },
    network::RegionNetwork,
};

const SPOT_PRIORITY: &str = "Spot";
const SPOT_EVICTION_POLICY: &str = "Delete";
const SPOT_MAX_PRICE_UP_TO_ON_DEMAND: f64 = -1.0;
pub const OS_DISK_SIZE_GB: u32 = 30;
const ADMIN_USERNAME: &str = "azureuser";
const VM_NAME_RANDOM_LENGTH: usize = 12;
const ADMIN_PASSWORD_RANDOM_LENGTH: usize = 16;

pub async fn spawn_instance(
    client: &AzureClient,
    region_network: &RegionNetwork,
    params: &SpawnInstanceParams<'_>,
) -> Result<InstanceInfo> {
    let location = params.region;
    debug!(%location, "spawning instance");
    let vm_name = build_vm_name();
    let resource_group = build_resource_group_name(location);

    match provision_virtual_machine(client, region_network, &resource_group, &vm_name, params).await
    {
        Ok(instance) => {
            info!(%vm_name, %location, "vm created");
            Ok(instance)
        }
        Err(error) => {
            warn!(%location, %vm_name, "spawn failed, cleaning up vm");
            cleanup_vm_resources(client, &resource_group, &vm_name).await;
            Err(error)
        }
    }
}

pub async fn terminate_instance(client: &AzureClient, instance_id: &str) -> Result<()> {
    debug!(%instance_id, "terminating instance");
    let (resource_group, vm_name) = parse_instance_id(instance_id)?;
    let vm_url = client.build_resource_url(&ArmResource::virtual_machine(resource_group, vm_name));

    let operation_url = client.delete(&vm_url).await?;
    if let Some(operation_url) = operation_url {
        client.wait_for_async_operation(&operation_url).await?;
    }

    info!(%vm_name, "vm deleted");
    cleanup_vm_resources(client, resource_group, vm_name).await;
    Ok(())
}

pub async fn list_instances(client: &AzureClient, location: &str) -> Result<Vec<InstanceInfo>> {
    let all_instances = list_all_instances(client).await?;
    Ok(all_instances
        .into_iter()
        .filter(|instance| instance.region == location)
        .collect())
}

pub async fn list_all_instances(client: &AzureClient) -> Result<Vec<InstanceInfo>> {
    debug!("listing all virtual machines across subscription");
    let path = client.build_subscription_path("/providers/Microsoft.Compute/virtualMachines");
    let url = AzureClient::build_arm_url(&path, API_VERSION_COMPUTE);
    let response: VmListResponse = client.get(&url).await?;

    let managed_vms: Vec<ManagedVm> = response
        .value
        .unwrap_or_default()
        .into_iter()
        .filter(is_managed_vm)
        .filter_map(ManagedVm::from_response)
        .collect();
    let addresses_by_resource_group =
        list_addresses_by_resource_group(client, &managed_vms).await?;

    let instances: Vec<InstanceInfo> = managed_vms
        .iter()
        .filter_map(|managed_vm| {
            let addresses = addresses_by_resource_group.get(managed_vm.resource_group.as_str())?;
            Some(managed_vm.build_instance_info(addresses))
        })
        .filter(|instance| instance.state.is_listed())
        .collect();
    debug!(count = instances.len(), "instances listed");
    Ok(instances)
}

async fn provision_virtual_machine(
    client: &AzureClient,
    region_network: &RegionNetwork,
    resource_group: &str,
    vm_name: &str,
    params: &SpawnInstanceParams<'_>,
) -> Result<InstanceInfo> {
    let location = params.region;
    let network_lifetime = select_network_lifetime(params.capacity_mode);
    let nic_id =
        create_vm_network(client, region_network, location, vm_name, network_lifetime).await?;
    let custom_data = build_startup_script(params)?;
    let launch_spec = VmLaunchSpec {
        location,
        vm_name,
        nic_id: &nic_id,
        custom_data: &custom_data,
        admin_password: &build_admin_password(),
        spawn_id: params.spawn_id,
        capacity_mode: params.capacity_mode,
    };

    let vm_url = client.build_resource_url(&ArmResource::virtual_machine(resource_group, vm_name));
    let vm_sizes = rank_vm_sizes(client, location, params.capacity_mode).await;
    let (operation_url, vm_size) =
        create_vm_with_size_fallback(client, &vm_url, &launch_spec, &vm_sizes).await?;
    if let Some(operation_url) = operation_url {
        client.wait_for_async_operation(&operation_url).await?;
    }

    let public_ip_v4 = read_public_ip_or_warn(client, location, vm_name, IpVersion::V4).await;
    let public_ip_v6 = read_public_ip_or_warn(client, location, vm_name, IpVersion::V6).await;
    let launched_at = read_creation_time_or_now(client, &vm_url).await;

    Ok(InstanceInfo {
        id: format!("{resource_group}/{vm_name}"),
        name: Some(vm_name.to_string()),
        region: location.to_string(),
        state: InstanceState::Running,
        error_reason: None,
        public_ip_v4,
        public_ip_v6,
        provider: CloudProviderName::Azure,
        instance_type: vm_size.name.clone(),
        launched_at: Some(launched_at),
        spawn_id: Some(params.spawn_id.to_string()),
        capacity_mode: params.capacity_mode,
    })
}

async fn create_vm_network(
    client: &AzureClient,
    region_network: &RegionNetwork,
    location: &str,
    vm_name: &str,
    lifetime: NetworkLifetime,
) -> Result<String> {
    let public_ipv4_id = ensure_public_ip(client, location, vm_name, IpVersion::V4).await?;
    let public_ipv6_id = ensure_public_ip(client, location, vm_name, IpVersion::V6).await?;
    create_nic(
        client,
        &NicSpec {
            location,
            vm_name,
            subnet_id: &region_network.subnet_id,
            public_ipv4_id: &public_ipv4_id,
            public_ipv6_id: &public_ipv6_id,
            network_security_group_id: &region_network.network_security_group_id,
            lifetime,
        },
    )
    .await
}

fn build_startup_script(params: &SpawnInstanceParams<'_>) -> Result<String> {
    let script = generate_server_startup_script(
        PackageManager::Apt,
        params.server_private_key,
        params.client_public_key,
    )?;
    Ok(BASE64.encode(script.as_bytes()))
}

struct VmLaunchSpec<'a> {
    location: &'a str,
    vm_name: &'a str,
    nic_id: &'a str,
    custom_data: &'a str,
    admin_password: &'a str,
    spawn_id: &'a str,
    capacity_mode: CapacityMode,
}

async fn create_vm_with_size_fallback<'a>(
    client: &AzureClient,
    vm_url: &str,
    launch_spec: &VmLaunchSpec<'_>,
    vm_sizes: &'a [VmSize],
) -> Result<(Option<String>, &'a VmSize)> {
    let location = launch_spec.location;
    for vm_size in vm_sizes {
        let body = build_vm_request(launch_spec, vm_size);
        match client.put(vm_url, &body).await {
            Ok(operation_url) => {
                debug!(vm_name = %launch_spec.vm_name, vm_size = %vm_size.name, "creating vm");
                return Ok((operation_url, vm_size));
            }
            Err(error) if error.is_vm_size_refusal() => {
                warn!(vm_size = %vm_size.name, %location, %error, "vm size refused");
            }
            Err(error) => return Err(error),
        }
    }

    Err(AzureError::NoVmSizeAvailable {
        location: location.to_string(),
    })
}

const fn select_network_lifetime(capacity_mode: CapacityMode) -> NetworkLifetime {
    match capacity_mode {
        CapacityMode::OnDemand => NetworkLifetime::RemovedByTermination,
        CapacityMode::Spot => NetworkLifetime::DeletedWithVm,
    }
}

fn build_vm_request(launch_spec: &VmLaunchSpec<'_>, vm_size: &VmSize) -> VmRequest {
    let is_spot = launch_spec.capacity_mode == CapacityMode::Spot;
    let mut tags = build_managed_tags();
    tags.insert(
        SPAWN_ID_TAG_KEY.to_string(),
        launch_spec.spawn_id.to_string(),
    );

    VmRequest {
        location: launch_spec.location.to_string(),
        tags,
        properties: VmProperties {
            priority: is_spot.then(|| SPOT_PRIORITY.to_string()),
            eviction_policy: is_spot.then(|| SPOT_EVICTION_POLICY.to_string()),
            billing_profile: is_spot.then_some(BillingProfile {
                max_price: SPOT_MAX_PRICE_UP_TO_ON_DEMAND,
            }),
            hardware_profile: HardwareProfile {
                vm_size: vm_size.name.clone(),
            },
            os_profile: OsProfile {
                computer_name: launch_spec.vm_name.to_string(),
                admin_username: ADMIN_USERNAME.to_string(),
                admin_password: launch_spec.admin_password.to_string(),
                linux_configuration: LinuxConfiguration {
                    disable_password_authentication: false,
                    provision_vm_agent: true,
                },
                custom_data: launch_spec.custom_data.to_string(),
            },
            storage_profile: StorageProfile {
                image_reference: build_image_reference(vm_size.architecture),
                os_disk: OsDisk {
                    create_option: "FromImage".to_string(),
                    delete_option: "Delete".to_string(),
                    disk_size_gb: OS_DISK_SIZE_GB,
                },
            },
            network_profile: NetworkProfile {
                network_interfaces: vec![build_deletable_reference(
                    launch_spec.nic_id,
                    select_network_lifetime(launch_spec.capacity_mode),
                )],
            },
        },
    }
}

async fn read_public_ip_or_warn(
    client: &AzureClient,
    location: &str,
    vm_name: &str,
    version: IpVersion,
) -> String {
    match get_public_ip_address(client, location, vm_name, version).await {
        Ok(address) => address,
        Err(error) => {
            warn!(%error, "could not read {} address of VM '{vm_name}'",
                version.get_address_version()
            );
            String::new()
        }
    }
}

async fn read_creation_time_or_now(client: &AzureClient, vm_url: &str) -> Timestamp {
    match client.get::<VmResponse>(vm_url).await {
        Ok(virtual_machine) => parse_creation_time(&virtual_machine).unwrap_or_else(Timestamp::now),
        Err(error) => {
            warn!(%error, "could not read VM creation time, using current time");
            Timestamp::now()
        }
    }
}

fn parse_creation_time(virtual_machine: &VmResponse) -> Option<Timestamp> {
    virtual_machine
        .properties
        .as_ref()
        .and_then(|properties| properties.time_created.as_deref())
        .and_then(|timestamp| timestamp.parse::<Timestamp>().ok())
}

fn build_vm_name() -> String {
    format!(
        "{RESOURCE_NAME_PREFIX}-{}",
        build_random_suffix(VM_NAME_RANDOM_LENGTH).to_lowercase()
    )
}

fn build_admin_password() -> String {
    format!(
        "Byocvpn!{}",
        build_random_suffix(ADMIN_PASSWORD_RANDOM_LENGTH).to_uppercase()
    )
}

fn build_random_suffix(length: usize) -> String {
    Uuid::new_v4()
        .simple()
        .to_string()
        .chars()
        .take(length)
        .collect()
}

async fn list_addresses_by_resource_group<'a>(
    client: &AzureClient,
    managed_vms: &'a [ManagedVm],
) -> Result<HashMap<&'a str, PublicIpAddresses>> {
    let mut resource_groups: Vec<&str> = managed_vms
        .iter()
        .map(|managed_vm| managed_vm.resource_group.as_str())
        .collect();
    resource_groups.sort_unstable();
    resource_groups.dedup();

    let addresses = try_join_all(
        resource_groups
            .iter()
            .map(|resource_group| list_public_ip_addresses(client, resource_group)),
    )
    .await?;
    Ok(resource_groups.into_iter().zip(addresses).collect())
}

fn is_managed_vm(virtual_machine: &VmResponse) -> bool {
    virtual_machine
        .tags
        .as_ref()
        .and_then(|tags| tags.get(MANAGED_BY_TAG_KEY))
        .is_some_and(|tag_value| tag_value == MANAGED_BY_TAG_VALUE)
}

struct ManagedVm {
    name: String,
    location: String,
    resource_group: String,
    state: InstanceState,
    instance_type: String,
    launched_at: Option<Timestamp>,
    spawn_id: Option<String>,
    capacity_mode: CapacityMode,
}

impl ManagedVm {
    fn from_response(virtual_machine: VmResponse) -> Option<Self> {
        let launched_at = parse_creation_time(&virtual_machine);
        let name = virtual_machine.name?;
        let location = virtual_machine.location?;
        let resource_group = extract_resource_group_from_id(virtual_machine.id.as_deref()?)
            .unwrap_or("unknown")
            .to_string();
        let properties = virtual_machine.properties;

        let state = properties
            .as_ref()
            .and_then(|properties| properties.provisioning_state.clone())
            .map_or(InstanceState::Unknown, InstanceState::from);
        let capacity_mode = read_capacity_mode(
            properties
                .as_ref()
                .and_then(|properties| properties.priority.as_deref()),
        );
        let instance_type = properties
            .as_ref()
            .and_then(|properties| properties.hardware_profile.as_ref())
            .and_then(|hardware_profile| hardware_profile.vm_size.clone())
            .unwrap_or_default();
        let spawn_id = virtual_machine
            .tags
            .as_ref()
            .and_then(|tags| tags.get(SPAWN_ID_TAG_KEY))
            .cloned();

        Some(Self {
            name,
            location,
            resource_group,
            state,
            instance_type,
            launched_at,
            spawn_id,
            capacity_mode,
        })
    }

    fn build_instance_info(&self, addresses: &PublicIpAddresses) -> InstanceInfo {
        InstanceInfo {
            id: format!("{}/{}", self.resource_group, self.name),
            name: Some(self.name.clone()),
            region: self.location.clone(),
            state: self.state,
            error_reason: None,
            public_ip_v4: addresses.get_address(&self.resource_group, &self.name, IpVersion::V4),
            public_ip_v6: addresses.get_address(&self.resource_group, &self.name, IpVersion::V6),
            provider: CloudProviderName::Azure,
            instance_type: self.instance_type.clone(),
            launched_at: self.launched_at,
            spawn_id: self.spawn_id.clone(),
            capacity_mode: self.capacity_mode,
        }
    }
}

fn read_capacity_mode(priority: Option<&str>) -> CapacityMode {
    if priority == Some(SPOT_PRIORITY) {
        CapacityMode::Spot
    } else {
        CapacityMode::OnDemand
    }
}

fn parse_instance_id(instance_id: &str) -> Result<(&str, &str)> {
    instance_id
        .split_once('/')
        .ok_or(AzureError::InvalidInstanceId)
}

#[cfg(test)]
mod tests {
    use std::{error::Error as StdError, result::Result as StdResult};

    use serde_json::{Value, json, to_value};

    use super::*;
    use crate::image::ImageArchitecture;

    const NIC_ID: &str = "/subscriptions/test/networkInterfaces/byocvpn-test-nic";

    fn build_x64_size(name: &str) -> VmSize {
        VmSize {
            name: name.to_string(),
            architecture: ImageArchitecture::X64,
        }
    }

    fn build_request_json(
        capacity_mode: CapacityMode,
        vm_size: &VmSize,
    ) -> StdResult<Value, Box<dyn StdError>> {
        let launch_spec = VmLaunchSpec {
            location: "westeurope",
            vm_name: "byocvpn-test",
            nic_id: NIC_ID,
            custom_data: "",
            admin_password: "",
            spawn_id: "spawn-1",
            capacity_mode,
        };
        Ok(to_value(build_vm_request(&launch_spec, vm_size))?)
    }

    #[test]
    fn an_on_demand_vm_request_has_no_spot_fields() -> StdResult<(), Box<dyn StdError>> {
        let request = build_request_json(CapacityMode::OnDemand, &build_x64_size("Standard_B1s"))?;

        assert_eq!(request.pointer("/properties/priority"), None);
        assert_eq!(request.pointer("/properties/evictionPolicy"), None);
        assert_eq!(request.pointer("/properties/billingProfile"), None);
        assert_eq!(
            request.pointer("/properties/networkProfile/networkInterfaces"),
            Some(&json!([{ "id": NIC_ID }]))
        );
        assert_eq!(
            request.pointer("/properties/storageProfile/imageReference/sku"),
            Some(&json!("22_04-lts-gen2"))
        );
        Ok(())
    }

    #[test]
    fn a_spot_vm_is_deleted_on_eviction_together_with_its_network_interface()
    -> StdResult<(), Box<dyn StdError>> {
        let request = build_request_json(CapacityMode::Spot, &build_x64_size("Standard_B2ats_v2"))?;

        assert_eq!(
            request.pointer("/properties/priority"),
            Some(&json!("Spot"))
        );
        assert_eq!(
            request.pointer("/properties/evictionPolicy"),
            Some(&json!("Delete"))
        );
        assert_eq!(
            request.pointer("/properties/billingProfile"),
            Some(&json!({ "maxPrice": -1.0 }))
        );
        assert_eq!(
            request.pointer("/properties/networkProfile/networkInterfaces"),
            Some(&json!([{ "id": NIC_ID, "properties": { "deleteOption": "Delete" } }]))
        );
        Ok(())
    }

    #[test]
    fn an_arm_size_boots_the_arm_image() -> StdResult<(), Box<dyn StdError>> {
        let request = build_request_json(
            CapacityMode::OnDemand,
            &VmSize {
                name: "Standard_B2pts_v2".to_string(),
                architecture: ImageArchitecture::Arm64,
            },
        )?;

        assert_eq!(
            request.pointer("/properties/storageProfile/imageReference/sku"),
            Some(&json!("22_04-lts-arm64"))
        );
        assert_eq!(
            request.pointer("/properties/hardwareProfile/vmSize"),
            Some(&json!("Standard_B2pts_v2"))
        );
        Ok(())
    }

    #[test]
    fn a_listed_vm_is_spot_only_when_its_priority_says_so() {
        assert_eq!(read_capacity_mode(Some("Spot")), CapacityMode::Spot);
        assert_eq!(read_capacity_mode(Some("Regular")), CapacityMode::OnDemand);
        assert_eq!(read_capacity_mode(None), CapacityMode::OnDemand);
    }
}
