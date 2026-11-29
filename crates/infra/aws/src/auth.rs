use aws_credential_types::Credentials;
use aws_sdk_ec2::config::{BehaviorVersion, Region, SharedCredentialsProvider, SharedHttpClient};
use aws_smithy_http_client::{
    Builder as HttpClientBuilder, Connector,
    proxy::ProxyConfig,
    tls::{Provider as TlsProvider, rustls_provider::CryptoMode},
};
use aws_types::SdkConfig;

use crate::credentials::AwsCredentials;

const DEFAULT_REGION: &str = "us-east-1";
const CREDENTIALS_PROVIDER_NAME: &str = "byocvpn";

pub fn build_sdk_config(credentials: &AwsCredentials, region: Option<&str>) -> SdkConfig {
    let sdk_credentials = Credentials::new(
        credentials.access_key_id.clone(),
        credentials.secret_access_key.clone(),
        None,
        None,
        CREDENTIALS_PROVIDER_NAME,
    );
    SdkConfig::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new(region.unwrap_or(DEFAULT_REGION).to_string()))
        .credentials_provider(SharedCredentialsProvider::new(sdk_credentials))
        .http_client(build_http_client())
        .build()
}

fn build_http_client() -> SharedHttpClient {
    HttpClientBuilder::new().build_with_connector_fn(|settings, runtime_components| {
        let mut connector_builder = Connector::builder();
        connector_builder.set_connector_settings(settings.cloned());
        if let Some(components) = runtime_components {
            connector_builder.set_sleep_impl(components.sleep_impl());
        }
        connector_builder
            .proxy_config(ProxyConfig::from_env())
            .tls_provider(TlsProvider::Rustls(CryptoMode::AwsLc))
            .build()
    })
}
