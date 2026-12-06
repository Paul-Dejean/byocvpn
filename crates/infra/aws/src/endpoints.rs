#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AwsEndpoints {
    base_url: Option<String>,
}

impl AwsEndpoints {
    #[cfg(any(test, feature = "test-util"))]
    pub fn rooted_at(base_url: &str) -> Self {
        Self {
            base_url: Some(base_url.to_string()),
        }
    }

    pub(crate) fn build_service_url(&self, service: &str, region: &str) -> Option<String> {
        self.base_url
            .as_ref()
            .map(|base_url| format!("{base_url}/{service}.{region}"))
    }
}
