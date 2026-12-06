use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    sync::Arc,
};

use async_trait::async_trait;
use azure_core::credentials::{Secret, TokenCredential};
use azure_identity::ClientSecretCredential;
use byocvpn_core::error::Result as CoreResult;
use tracing::debug;

use crate::error::{AzureError, Result};

const MANAGEMENT_SCOPE: &str = "https://management.azure.com/.default";

#[async_trait]
pub trait AccessTokenSource: Debug + Send + Sync {
    async fn fetch_access_token(&self) -> CoreResult<String>;
}

pub struct ClientSecretTokenSource {
    credential: Arc<ClientSecretCredential>,
}

impl ClientSecretTokenSource {
    pub fn new(tenant_id: &str, application_id: &str, secret_value: &str) -> Result<Self> {
        let secret = Secret::new(secret_value.to_string());
        Ok(Self {
            credential: ClientSecretCredential::new(
                tenant_id,
                application_id.to_string(),
                secret,
                None,
            )?,
        })
    }
}

impl Debug for ClientSecretTokenSource {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter
            .debug_struct("ClientSecretTokenSource")
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl AccessTokenSource for ClientSecretTokenSource {
    async fn fetch_access_token(&self) -> CoreResult<String> {
        debug!("acquiring management API access token");
        let token_response = self
            .credential
            .get_token(&[MANAGEMENT_SCOPE], None)
            .await
            .map_err(AzureError::Authentication)?;
        debug!("access token acquired successfully");
        Ok(token_response.token.secret().to_string())
    }
}
