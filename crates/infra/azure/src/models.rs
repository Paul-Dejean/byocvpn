use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::state::{AzureOperationStatus, AzureProvisioningState, AzureRegistrationState};

#[derive(Deserialize)]
pub struct AsyncOperationResponse {
    pub status: Option<AzureOperationStatus>,
    pub error: Option<AsyncOperationError>,
}

#[derive(Deserialize)]
pub struct AsyncOperationError {
    pub message: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRegistrationResponse {
    pub registration_state: Option<AzureRegistrationState>,
}

#[derive(Serialize)]
pub struct EmptyRequest {}

#[derive(Serialize)]
pub struct ResourceGroupRequest {
    pub location: String,
    pub tags: HashMap<String, String>,
}

#[derive(Serialize)]
pub struct NsgRequest {
    pub location: String,
    pub tags: HashMap<String, String>,
    pub properties: NsgProperties,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NsgProperties {
    pub security_rules: Vec<SecurityRule>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SecurityRule {
    pub name: String,
    pub properties: SecurityRuleProperties,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SecurityRuleProperties {
    pub priority: u32,
    pub protocol: String,
    pub access: String,
    pub direction: String,
    pub source_address_prefix: String,
    pub source_port_range: String,
    pub destination_address_prefix: String,
    pub destination_port_range: String,
}

#[derive(Deserialize)]
pub struct NsgResponse {
    pub location: Option<String>,
    pub tags: Option<HashMap<String, String>>,
    pub properties: Option<NsgResponseProperties>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NsgResponseProperties {
    pub security_rules: Option<Vec<SecurityRule>>,
}

#[derive(Serialize)]
pub struct VnetRequest {
    pub location: String,
    pub tags: HashMap<String, String>,
    pub properties: VnetProperties,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VnetProperties {
    pub address_space: AddressSpace,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddressSpace {
    pub address_prefixes: Vec<String>,
}

#[derive(Serialize)]
pub struct SubnetRequest {
    pub properties: SubnetRequestProperties,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubnetRequestProperties {
    pub address_prefixes: Vec<String>,
    pub network_security_group: ResourceReference,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ResourceReference {
    pub id: String,
}

#[derive(Deserialize)]
pub struct SubnetResponse {
    pub properties: Option<SubnetResponseProperties>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubnetResponseProperties {
    pub address_prefixes: Option<Vec<String>>,
    pub network_security_group: Option<ResourceReference>,
}

#[derive(Deserialize)]
pub struct LocationListResponse {
    pub value: Option<Vec<LocationItem>>,
}

#[derive(Deserialize)]
pub struct LocationItem {
    pub name: Option<String>,
    pub metadata: Option<LocationMetadata>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationMetadata {
    pub region_category: Option<String>,
}

#[derive(Serialize)]
pub struct PublicIpRequest {
    pub location: String,
    pub sku: PublicIpSku,
    pub tags: HashMap<String, String>,
    pub properties: PublicIpProperties,
}

#[derive(Serialize)]
pub struct PublicIpSku {
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicIpProperties {
    pub public_ip_allocation_method: String,
    #[serde(rename = "publicIPAddressVersion")]
    pub public_ip_address_version: String,
}

#[derive(Deserialize)]
pub struct PublicIpResponse {
    pub properties: Option<PublicIpResponseProperties>,
}

#[derive(Deserialize)]
pub struct PublicIpListResponse {
    pub value: Option<Vec<PublicIpListItem>>,
}

#[derive(Deserialize)]
pub struct PublicIpListItem {
    pub name: Option<String>,
    pub properties: Option<PublicIpResponseProperties>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicIpResponseProperties {
    pub ip_address: Option<String>,
}

#[derive(Serialize)]
pub struct NicRequest {
    pub location: String,
    pub tags: HashMap<String, String>,
    pub properties: NicProperties,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NicProperties {
    pub network_security_group: ResourceReference,
    pub ip_configurations: Vec<IpConfiguration>,
}

#[derive(Serialize)]
pub struct IpConfiguration {
    pub name: String,
    pub properties: IpConfigurationProperties,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpConfigurationProperties {
    pub private_ip_allocation_method: String,
    #[serde(rename = "privateIPAddressVersion")]
    pub private_ip_address_version: String,
    pub subnet: ResourceReference,
    pub public_ip_address: DeletableResourceReference,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

#[derive(Serialize)]
pub struct VmRequest {
    pub location: String,
    pub tags: HashMap<String, String>,
    pub properties: VmProperties,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VmProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eviction_policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_profile: Option<BillingProfile>,
    pub hardware_profile: HardwareProfile,
    pub os_profile: OsProfile,
    pub storage_profile: StorageProfile,
    pub network_profile: NetworkProfile,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BillingProfile {
    pub max_price: f64,
}

#[derive(Serialize)]
pub struct DeletableResourceReference {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<DeleteOptionProperties>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOptionProperties {
    pub delete_option: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareProfile {
    pub vm_size: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsProfile {
    pub computer_name: String,
    pub admin_username: String,
    pub admin_password: String,
    pub linux_configuration: LinuxConfiguration,
    pub custom_data: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxConfiguration {
    pub disable_password_authentication: bool,
    pub provision_vm_agent: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageProfile {
    pub image_reference: ImageReference,
    pub os_disk: OsDisk,
}

#[derive(Serialize)]
pub struct ImageReference {
    pub publisher: String,
    pub offer: String,
    pub sku: String,
    pub version: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsDisk {
    pub create_option: String,
    pub delete_option: String,
    pub disk_size_gb: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkProfile {
    pub network_interfaces: Vec<DeletableResourceReference>,
}

#[derive(Deserialize)]
pub struct VmListResponse {
    pub value: Option<Vec<VmResponse>>,
}

#[derive(Deserialize)]
pub struct VmResponse {
    pub id: Option<String>,
    pub name: Option<String>,
    pub location: Option<String>,
    pub tags: Option<HashMap<String, String>>,
    pub properties: Option<VmResponseProperties>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmResponseProperties {
    pub provisioning_state: Option<AzureProvisioningState>,
    pub priority: Option<String>,
    pub hardware_profile: Option<HardwareProfileResponse>,
    pub time_created: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareProfileResponse {
    pub vm_size: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSkuListResponse {
    #[serde(default)]
    pub value: Vec<ResourceSku>,
    pub next_link: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSku {
    pub name: Option<String>,
    pub resource_type: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<ResourceSkuCapability>,
    #[serde(default)]
    pub restrictions: Vec<ResourceSkuRestriction>,
}

#[derive(Deserialize)]
pub struct ResourceSkuCapability {
    pub name: String,
    pub value: String,
}

#[derive(Deserialize)]
pub struct ResourceSkuRestriction {
    #[serde(rename = "type")]
    pub restriction_type: Option<String>,
}

impl ResourceSku {
    pub fn find_capability(&self, capability_name: &str) -> Option<&str> {
        self.capabilities
            .iter()
            .find(|capability| capability.name == capability_name)
            .map(|capability| capability.value.as_str())
    }
}
