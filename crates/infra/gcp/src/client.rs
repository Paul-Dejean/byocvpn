use byocvpn_core::managed_resources::ResourceNamespace;
use google_cloud_auth::credentials::Credentials;
use google_cloud_compute_v1::client::{
    Firewalls, Images, Instances, Networks, Regions, Subnetworks,
};
use google_cloud_gax::client_builder::ClientBuilder;
use reqwest::{Client as HttpClient, Method, Response};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::from_str;
use tracing::{debug, instrument};

use crate::{
    auth::fetch_bearer_token,
    endpoints::GcpEndpoints,
    error::{ApiRequest, GcpError, Result},
};

const RESOURCE_LINK_BASE_URL: &str = "https://www.googleapis.com/compute/v1/projects";

#[derive(Debug)]
pub struct GcpClient {
    pub http: HttpClient,
    pub credentials: Credentials,
    pub project_id: String,
    pub endpoints: GcpEndpoints,
    pub namespace: ResourceNamespace,
    pub instances: Instances,
    pub networks: Networks,
    pub subnetworks: Subnetworks,
    pub firewalls: Firewalls,
    pub regions: Regions,
    pub images: Images,
}

impl GcpClient {
    pub async fn connect(
        credentials: Credentials,
        project_id: String,
        endpoints: GcpEndpoints,
    ) -> Result<Self> {
        let compute_url_override = endpoints.get_compute_url_override();
        let instances = apply_endpoint(Instances::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("instances"))?;
        let networks = apply_endpoint(Networks::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("networks"))?;
        let subnetworks = apply_endpoint(Subnetworks::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("subnetworks"))?;
        let firewalls = apply_endpoint(Firewalls::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("firewalls"))?;
        let regions = apply_endpoint(Regions::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("regions"))?;
        let images = apply_endpoint(Images::builder(), compute_url_override)
            .with_credentials(credentials.clone())
            .build()
            .await
            .map_err(GcpError::client_build("images"))?;

        Ok(Self {
            http: HttpClient::new(),
            credentials,
            project_id,
            endpoints,
            namespace: ResourceNamespace::default(),
            instances,
            networks,
            subnetworks,
            firewalls,
            regions,
            images,
        })
    }

    pub fn build_resource_link(&self, path: &str) -> String {
        format!("{RESOURCE_LINK_BASE_URL}/{}/{path}", self.project_id)
    }

    pub fn build_service_usage_url(&self, path: &str) -> String {
        format!("{}/{path}", self.endpoints.get_service_usage_url())
    }

    pub fn build_project_url(&self, path: &str) -> String {
        format!(
            "{}/projects/{}{path}",
            self.endpoints.get_cloud_resource_manager_url(),
            self.project_id
        )
    }

    pub fn build_billing_catalog_url(&self, path: &str) -> String {
        format!("{}/{path}", self.endpoints.get_billing_catalog_url())
    }

    pub async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let request = ApiRequest::new(Method::GET, url);
        let response = self.send_request(&request, None::<&()>).await?;
        parse_json_response(&request, response).await
    }

    pub async fn post<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T> {
        let request = ApiRequest::new(Method::POST, url);
        let response = self.send_request(&request, Some(body)).await?;
        parse_json_response(&request, response).await
    }

    #[instrument(
        level = "debug",
        skip_all,
        fields(method = %request.get_method(), url = %request.get_url())
    )]
    async fn send_request<B: Serialize + Sync>(
        &self,
        request: &ApiRequest,
        body: Option<&B>,
    ) -> Result<Response> {
        let token = fetch_bearer_token(&self.credentials).await?;
        let mut http_request = self
            .http
            .request(request.get_method().clone(), request.get_url())
            .bearer_auth(&token);
        if let Some(body) = body {
            http_request = http_request.json(body);
        }
        http_request
            .send()
            .await
            .map_err(|source| request.transport(source))
    }
}

fn apply_endpoint<Factory, CredentialsOption>(
    builder: ClientBuilder<Factory, CredentialsOption>,
    compute_url_override: Option<&str>,
) -> ClientBuilder<Factory, CredentialsOption> {
    match compute_url_override {
        Some(compute_url) => builder.with_endpoint(compute_url),
        None => builder,
    }
}

async fn parse_json_response<T: DeserializeOwned>(
    request: &ApiRequest,
    response: Response,
) -> Result<T> {
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|source| request.transport(source))?;

    if !status.is_success() {
        debug!(%request, %status, %body, "request rejected");
        return Err(request.rejected(status, &body));
    }

    debug!(%request, %status, "request succeeded");
    let json_text = if body.is_empty() { "null" } else { &body };
    from_str(json_text).map_err(|source| request.invalid_json(source))
}
