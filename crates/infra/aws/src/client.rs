use aws_sdk_ec2::{Client as Ec2Client, types::Tag};
use aws_sdk_iam::Client as IamClient;
use aws_sdk_pricing::Client as PricingClient;
use aws_sdk_ssm::Client as SsmClient;
use aws_sdk_sts::Client as StsClient;
use aws_types::SdkConfig;
use byocvpn_core::managed_resources::{MANAGED_BY_TAG_KEY, ResourceNamespace};

use crate::{auth::build_sdk_config, credentials::AwsCredentials, endpoints::AwsEndpoints};

const PRICING_API_REGION: &str = "us-east-1";
const EC2_SERVICE: &str = "ec2";
const SSM_SERVICE: &str = "ssm";
const STS_SERVICE: &str = "sts";
const IAM_SERVICE: &str = "iam";
const PRICING_SERVICE: &str = "pricing";

pub struct AwsClient {
    pub ec2: Ec2Client,
    pub ssm: SsmClient,
    pub sts: StsClient,
    pub iam: IamClient,
    pub pricing: PricingClient,
    pub namespace: ResourceNamespace,
}

impl AwsClient {
    pub fn new(
        credentials: &AwsCredentials,
        region: Option<&str>,
        endpoints: &AwsEndpoints,
        namespace: &ResourceNamespace,
    ) -> Self {
        let sdk_config = build_sdk_config(credentials, region);
        let pricing_sdk_config = build_sdk_config(credentials, Some(PRICING_API_REGION));
        Self {
            ec2: Ec2Client::new(&select_service_endpoint(
                &sdk_config,
                endpoints,
                EC2_SERVICE,
            )),
            ssm: SsmClient::new(&select_service_endpoint(
                &sdk_config,
                endpoints,
                SSM_SERVICE,
            )),
            sts: StsClient::new(&select_service_endpoint(
                &sdk_config,
                endpoints,
                STS_SERVICE,
            )),
            iam: IamClient::new(&select_service_endpoint(
                &sdk_config,
                endpoints,
                IAM_SERVICE,
            )),
            pricing: PricingClient::new(&select_service_endpoint(
                &pricing_sdk_config,
                endpoints,
                PRICING_SERVICE,
            )),
            namespace: namespace.clone(),
        }
    }

    pub fn build_managed_tag(&self) -> Tag {
        Tag::builder()
            .key(MANAGED_BY_TAG_KEY)
            .value(self.namespace.as_str())
            .build()
    }
}

fn select_service_endpoint(
    sdk_config: &SdkConfig,
    endpoints: &AwsEndpoints,
    service: &str,
) -> SdkConfig {
    let region = sdk_config
        .region()
        .map_or_else(String::new, ToString::to_string);
    endpoints.build_service_url(service, &region).map_or_else(
        || sdk_config.clone(),
        |service_url| sdk_config.to_builder().endpoint_url(service_url).build(),
    )
}
