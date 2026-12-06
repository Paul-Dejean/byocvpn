use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::cloud_provider::CloudProviderName;
use pretty_assertions::assert_eq;
use serde_json::{json, to_value};
use tempfile::tempdir;

use crate::support::{build_azure_credentials, build_gcp_credentials, build_oracle_credentials};

#[tokio::test]
async fn removes_the_credentials_of_the_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::delete(directory.path(), CloudProviderName::Azure).await?;

    // Then
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Azure)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "missing required credential: subscription_id");
    Ok(())
}

#[tokio::test]
async fn removes_the_account_of_the_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::delete(directory.path(), CloudProviderName::Azure).await?;

    // Then
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Azure).await?;
    assert_eq!(identity.map(|identity| identity.account_id), None);
    Ok(())
}

#[tokio::test]
async fn keeps_the_credentials_of_the_other_providers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::delete(directory.path(), CloudProviderName::Azure).await?;

    // Then
    let credentials =
        ProviderCredentials::load(directory.path(), CloudProviderName::Oracle).await?;
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "ORACLE",
            "tenancyOcid": "ocid1.tenancy.oc1..tenancy",
            "userOcid": "ocid1.user.oc1..user",
            "fingerprint": "12:34:56:78:9a:bc:de:f0:12:34:56:78:9a:bc:de:f0",
            "privateKeyPem": "-----BEGIN PRIVATE KEY-----\nMIIBVQIBADANBgkq\n-----END PRIVATE KEY-----",
            "region": "eu-paris-1"
        })
    );
    Ok(())
}

#[tokio::test]
async fn succeeds_when_nothing_was_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    let outcome = ProviderCredentials::delete(directory.path(), CloudProviderName::Azure).await;

    // Then
    assert_eq!(outcome.map_err(|error| error.to_string()), Ok(()));
    Ok(())
}

#[tokio::test]
async fn removes_the_oracle_credentials_when_oracle_is_deleted() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::delete(directory.path(), CloudProviderName::Oracle).await?;

    // Then
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Oracle)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "missing required credential: private_key_pem");
    Ok(())
}

#[tokio::test]
async fn removes_the_gcp_credentials_when_gcp_is_deleted() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_gcp_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::delete(directory.path(), CloudProviderName::Gcp).await?;

    // Then
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Gcp)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "missing required credential: project_id");
    Ok(())
}
