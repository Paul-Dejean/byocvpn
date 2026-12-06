use byocvpn_aws::AwsEndpoints;
use byocvpn_azure::AzureEndpoints;
use byocvpn_gcp::GcpEndpoints;
use byocvpn_oracle::OracleEndpoints;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudEndpoints {
    pub aws: AwsEndpoints,
    pub azure: AzureEndpoints,
    pub gcp: GcpEndpoints,
    pub oracle: OracleEndpoints,
}

impl CloudEndpoints {
    #[cfg(feature = "test-util")]
    pub fn rooted_at(base_url: &str) -> Self {
        Self {
            aws: AwsEndpoints::rooted_at(base_url),
            azure: AzureEndpoints::rooted_at(base_url),
            gcp: GcpEndpoints::rooted_at(base_url),
            oracle: OracleEndpoints::rooted_at(base_url),
        }
    }
}
