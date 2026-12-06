use std::collections::HashMap;

use serde::de::IgnoredAny;
use tracing::{debug, info, warn};

const DELETE_WITH_PARENT_OPTION: &str = "Delete";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkLifetime {
    RemovedByTermination,
    DeletedWithVm,
}

use crate::{
    arm_resource::{API_VERSION_NETWORK, ArmResource, IpVersion, build_resource_group_name},
    client::AzureClient,
    error::{AzureError, Result},
    models::{
        DeletableResourceReference, DeleteOptionProperties, IpConfiguration,
        IpConfigurationProperties, NicProperties, NicRequest, PublicIpListResponse,
        PublicIpProperties, PublicIpRequest, PublicIpResponse, PublicIpSku, ResourceReference,
    },
    resource_operations::{delete_resource, get_existing, put_and_wait},
};

pub async fn ensure_public_ip(
    client: &AzureClient,
    location: &str,
    vm_name: &str,
    version: IpVersion,
) -> Result<String> {
    let resource = ArmResource::public_ip(
        &build_resource_group_name(client.get_namespace(), location),
        vm_name,
        version,
    );
    if get_existing::<IgnoredAny>(client, &resource)
        .await?
        .is_some()
    {
        debug!(%resource, "already exists");
        return Ok(client.build_resource_id(&resource));
    }

    debug!(%resource, "creating");
    let body = PublicIpRequest {
        location: location.to_string(),
        sku: PublicIpSku {
            name: "Standard".to_string(),
        },
        tags: client.get_namespace().build_managed_tags(),
        properties: PublicIpProperties {
            public_ip_allocation_method: "Static".to_string(),
            public_ip_address_version: version.get_address_version().to_string(),
        },
    };
    put_and_wait(client, &resource, &body).await?;
    debug!(%resource, "created");
    Ok(client.build_resource_id(&resource))
}

pub async fn get_public_ip_address(
    client: &AzureClient,
    location: &str,
    vm_name: &str,
    version: IpVersion,
) -> Result<String> {
    let resource = ArmResource::public_ip(
        &build_resource_group_name(client.get_namespace(), location),
        vm_name,
        version,
    );
    let public_ip: PublicIpResponse = client.get(&client.build_resource_url(&resource)).await?;
    Ok(public_ip
        .properties
        .and_then(|properties| properties.ip_address)
        .unwrap_or_default())
}

#[derive(Default)]
pub struct PublicIpAddresses {
    addresses_by_resource_name: HashMap<String, String>,
}

impl PublicIpAddresses {
    pub fn get_address(&self, resource_group: &str, vm_name: &str, version: IpVersion) -> String {
        let resource = ArmResource::public_ip(resource_group, vm_name, version);
        self.addresses_by_resource_name
            .get(resource.get_name())
            .cloned()
            .unwrap_or_default()
    }
}

pub async fn list_public_ip_addresses(
    client: &AzureClient,
    resource_group: &str,
) -> Result<PublicIpAddresses> {
    let path = client.build_subscription_path(&format!(
        "/resourceGroups/{resource_group}/providers/Microsoft.Network/publicIPAddresses"
    ));
    let url = client.build_arm_url(&path, API_VERSION_NETWORK);
    let response: PublicIpListResponse = client.get(&url).await?;

    let addresses_by_resource_name = response
        .value
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let address = item.properties?.ip_address?;
            Some((item.name?, address))
        })
        .collect();
    Ok(PublicIpAddresses {
        addresses_by_resource_name,
    })
}

pub struct NicSpec<'a> {
    pub location: &'a str,
    pub vm_name: &'a str,
    pub subnet_id: &'a str,
    pub public_ipv4_id: &'a str,
    pub public_ipv6_id: &'a str,
    pub network_security_group_id: &'a str,
    pub lifetime: NetworkLifetime,
}

pub async fn create_nic(client: &AzureClient, nic_spec: &NicSpec<'_>) -> Result<String> {
    let location = nic_spec.location;
    let resource = ArmResource::network_interface(
        &build_resource_group_name(client.get_namespace(), location),
        nic_spec.vm_name,
    );

    let body = NicRequest {
        location: location.to_string(),
        tags: client.get_namespace().build_managed_tags(),
        properties: NicProperties {
            network_security_group: ResourceReference {
                id: nic_spec.network_security_group_id.to_string(),
            },
            ip_configurations: vec![
                build_ip_configuration(
                    "ipconfig1",
                    IpVersion::V4,
                    nic_spec.subnet_id,
                    build_deletable_reference(nic_spec.public_ipv4_id, nic_spec.lifetime),
                    true,
                ),
                build_ip_configuration(
                    "ipconfig2",
                    IpVersion::V6,
                    nic_spec.subnet_id,
                    build_deletable_reference(nic_spec.public_ipv6_id, nic_spec.lifetime),
                    false,
                ),
            ],
        },
    };

    debug!(%resource, %location, "creating");
    put_and_wait(client, &resource, &body).await?;
    debug!(%resource, %location, "created");
    Ok(client.build_resource_id(&resource))
}

pub async fn cleanup_vm_resources(
    client: &AzureClient,
    resource_group: &str,
    vm_name: &str,
) -> Result<()> {
    info!(%vm_name, %resource_group, "cleaning up network resources");
    let network_interface = ArmResource::network_interface(resource_group, vm_name);
    let public_ipv4 = ArmResource::public_ip(resource_group, vm_name, IpVersion::V4);
    let public_ipv6 = ArmResource::public_ip(resource_group, vm_name, IpVersion::V6);
    let network_interface_deletion = delete_resource(client, &network_interface).await;
    let (public_ipv4_deletion, public_ipv6_deletion) = tokio::join!(
        delete_resource(client, &public_ipv4),
        delete_resource(client, &public_ipv6),
    );

    let left_behind: Vec<&str> = [
        (&network_interface, network_interface_deletion),
        (&public_ipv4, public_ipv4_deletion),
        (&public_ipv6, public_ipv6_deletion),
    ]
    .into_iter()
    .filter_map(|(resource, deletion)| {
        let error = deletion.err()?;
        warn!(%resource, %error, "failed to delete");
        Some(resource.get_name())
    })
    .collect();
    if left_behind.is_empty() {
        return Ok(());
    }
    Err(AzureError::CleanupIncomplete {
        vm_name: vm_name.to_string(),
        resources: left_behind.join(", "),
    })
}

pub fn build_deletable_reference(
    resource_id: &str,
    lifetime: NetworkLifetime,
) -> DeletableResourceReference {
    DeletableResourceReference {
        id: resource_id.to_string(),
        properties: (lifetime == NetworkLifetime::DeletedWithVm).then(|| DeleteOptionProperties {
            delete_option: DELETE_WITH_PARENT_OPTION.to_string(),
        }),
    }
}

fn build_ip_configuration(
    name: &str,
    version: IpVersion,
    subnet_id: &str,
    public_ip_address: DeletableResourceReference,
    is_primary: bool,
) -> IpConfiguration {
    IpConfiguration {
        name: name.to_string(),
        properties: IpConfigurationProperties {
            private_ip_allocation_method: "Dynamic".to_string(),
            private_ip_address_version: version.get_address_version().to_string(),
            subnet: ResourceReference {
                id: subnet_id.to_string(),
            },
            public_ip_address,
            primary: is_primary.then_some(true),
        },
    }
}
