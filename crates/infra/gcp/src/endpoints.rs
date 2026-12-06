const PUBLIC_SERVICE_USAGE_URL: &str = "https://serviceusage.googleapis.com/v1";
const PUBLIC_CLOUD_RESOURCE_MANAGER_URL: &str = "https://cloudresourcemanager.googleapis.com/v1";
const PUBLIC_BILLING_CATALOG_URL: &str = "https://cloudbilling.googleapis.com/v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GcpEndpoints {
    compute_url_override: Option<String>,
    service_usage_url: String,
    cloud_resource_manager_url: String,
    billing_catalog_url: String,
}

impl GcpEndpoints {
    #[cfg(any(test, feature = "test-util"))]
    pub fn rooted_at(base_url: &str) -> Self {
        Self {
            compute_url_override: Some(base_url.to_string()),
            service_usage_url: format!("{base_url}/serviceusage/v1"),
            cloud_resource_manager_url: format!("{base_url}/cloudresourcemanager/v1"),
            billing_catalog_url: format!("{base_url}/cloudbilling/v1"),
        }
    }

    pub(crate) fn get_compute_url_override(&self) -> Option<&str> {
        self.compute_url_override.as_deref()
    }

    pub(crate) fn get_service_usage_url(&self) -> &str {
        &self.service_usage_url
    }

    pub(crate) fn get_cloud_resource_manager_url(&self) -> &str {
        &self.cloud_resource_manager_url
    }

    pub(crate) fn get_billing_catalog_url(&self) -> &str {
        &self.billing_catalog_url
    }
}

impl Default for GcpEndpoints {
    fn default() -> Self {
        Self {
            compute_url_override: None,
            service_usage_url: PUBLIC_SERVICE_USAGE_URL.to_string(),
            cloud_resource_manager_url: PUBLIC_CLOUD_RESOURCE_MANAGER_URL.to_string(),
            billing_catalog_url: PUBLIC_BILLING_CATALOG_URL.to_string(),
        }
    }
}
