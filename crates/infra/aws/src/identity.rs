use byocvpn_core::error::Result;
use tracing::{debug, instrument};

use crate::{client::AwsClient, credentials::AwsCredentials, error::AwsError};

#[instrument(level = "debug", skip_all, err(level = "debug"))]
pub async fn resolve_account_id(credentials: &AwsCredentials) -> Result<String> {
    let client = AwsClient::new(credentials, None);
    let identity = client
        .sts
        .get_caller_identity()
        .send()
        .await
        .map_err(AwsError::from)?;
    let account_id = identity.account().ok_or(AwsError::MissingField {
        resource: "caller identity",
        field: "account",
    })?;
    debug!(%account_id, "aws account resolved");
    Ok(account_id.to_string())
}
