const PUBLIC_SERVICE_URL_TEMPLATE: &str = "https://{service}.{region}.oraclecloud.com";
const PUBLIC_PRICE_LIST_URL: &str = "https://apexapps.oracle.com/pls/apex/cetools/api/v1/products/";
const SERVICE_PLACEHOLDER: &str = "{service}";
const REGION_PLACEHOLDER: &str = "{region}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleEndpoints {
    service_url_template: String,
    price_list_url: String,
}

impl OracleEndpoints {
    #[cfg(any(test, feature = "test-util"))]
    pub fn rooted_at(base_url: &str) -> Self {
        Self {
            service_url_template: format!("{base_url}/{SERVICE_PLACEHOLDER}.{REGION_PLACEHOLDER}"),
            price_list_url: format!("{base_url}/price-list/"),
        }
    }

    pub(crate) fn build_service_url(&self, service: &str, region: &str) -> String {
        self.service_url_template
            .replace(SERVICE_PLACEHOLDER, service)
            .replace(REGION_PLACEHOLDER, region)
    }

    pub(crate) fn get_price_list_url(&self) -> &str {
        &self.price_list_url
    }
}

impl Default for OracleEndpoints {
    fn default() -> Self {
        Self {
            service_url_template: PUBLIC_SERVICE_URL_TEMPLATE.to_string(),
            price_list_url: PUBLIC_PRICE_LIST_URL.to_string(),
        }
    }
}
