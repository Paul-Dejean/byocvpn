const PUBLIC_ARM_BASE_URL: &str = "https://management.azure.com";
const PUBLIC_RETAIL_PRICES_URL: &str = "https://prices.azure.com/api/retail/prices";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AzureEndpoints {
    arm_base_url: String,
    retail_prices_url: String,
}

impl AzureEndpoints {
    #[cfg(any(test, feature = "test-util"))]
    pub fn rooted_at(base_url: &str) -> Self {
        Self {
            arm_base_url: base_url.to_string(),
            retail_prices_url: format!("{base_url}/api/retail/prices"),
        }
    }

    pub(crate) fn get_arm_base_url(&self) -> &str {
        &self.arm_base_url
    }

    pub(crate) fn get_retail_prices_url(&self) -> &str {
        &self.retail_prices_url
    }
}

impl Default for AzureEndpoints {
    fn default() -> Self {
        Self {
            arm_base_url: PUBLIC_ARM_BASE_URL.to_string(),
            retail_prices_url: PUBLIC_RETAIL_PRICES_URL.to_string(),
        }
    }
}
