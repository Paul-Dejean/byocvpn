use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::cloud_provider::CloudProviderName;
use byocvpn_gcp::GcpCredentials;
use byocvpn_infra_test_support::ScriptedHttpServer;
use byocvpn_oracle::OracleCredentials;
use pretty_assertions::assert_eq;
use serde_json::{json, to_value};
use tempfile::tempdir;

use crate::support::{
    build_aws_credentials, build_azure_credentials, build_oracle_credentials, script_aws_account,
};

#[tokio::test]
async fn returns_the_aws_credentials_that_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    script_aws_account(&server);
    build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await?;

    // When
    let credentials = ProviderCredentials::load(directory.path(), CloudProviderName::Aws).await?;

    // Then
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "AWS",
            "accessKeyId": "AKIAIOSFODNN7EXAMPLE",
            "secretAccessKey": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
        })
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_azure_credentials_that_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    let credentials = ProviderCredentials::load(directory.path(), CloudProviderName::Azure).await?;

    // Then
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "AZURE",
            "subscriptionId": "11111111-2222-3333-4444-555555555555",
            "tenantId": "66666666-7777-8888-9999-000000000000",
            "applicationId": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "secretValue": "azure-secret-value"
        })
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_oracle_credentials_that_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    let credentials =
        ProviderCredentials::load(directory.path(), CloudProviderName::Oracle).await?;

    // Then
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
async fn returns_the_gcp_service_account_in_compact_form_when_it_was_saved_with_whitespace()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    ProviderCredentials::Gcp(GcpCredentials {
        project_id: "byocvpn-project".to_string(),
        service_account_json: "{\n  \"type\": \"service_account\"\n}".to_string(),
    })
    .save(directory.path(), &CloudEndpoints::default())
    .await?;

    // When
    let credentials = ProviderCredentials::load(directory.path(), CloudProviderName::Gcp).await?;

    // Then
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "GCP",
            "projectId": "byocvpn-project",
            "serviceAccountJson": "{\"type\":\"service_account\"}"
        })
    );
    Ok(())
}

#[tokio::test]
async fn returns_the_oracle_key_with_unix_line_ends_when_it_was_saved_with_windows_line_ends()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    ProviderCredentials::Oracle(OracleCredentials {
        tenancy_ocid: "ocid1.tenancy.oc1..tenancy".to_string(),
        user_ocid: "ocid1.user.oc1..user".to_string(),
        fingerprint: "12:34".to_string(),
        private_key_pem:
            "-----BEGIN PRIVATE KEY-----\r\nMIIBVQIBADANBgkq\r\n-----END PRIVATE KEY-----\r\n"
                .to_string(),
        region: "eu-paris-1".to_string(),
    })
    .save(directory.path(), &CloudEndpoints::default())
    .await?;

    // When
    let credentials =
        ProviderCredentials::load(directory.path(), CloudProviderName::Oracle).await?;

    // Then
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "ORACLE",
            "tenancyOcid": "ocid1.tenancy.oc1..tenancy",
            "userOcid": "ocid1.user.oc1..user",
            "fingerprint": "12:34",
            "privateKeyPem": "-----BEGIN PRIVATE KEY-----\nMIIBVQIBADANBgkq\n-----END PRIVATE KEY-----",
            "region": "eu-paris-1"
        })
    );
    Ok(())
}

#[tokio::test]
async fn reads_a_credentials_file_written_by_an_earlier_version() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccess_key_id=AKIAIOSFODNN7EXAMPLE\nsecret_access_key=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n",
    )?;

    // When
    let credentials = ProviderCredentials::load(directory.path(), CloudProviderName::Aws).await?;

    // Then
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "AWS",
            "accessKeyId": "AKIAIOSFODNN7EXAMPLE",
            "secretAccessKey": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
        })
    );
    Ok(())
}

#[tokio::test]
async fn fails_naming_the_missing_field_when_nothing_was_saved() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;

    // When
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Azure)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "missing required credential: subscription_id");
    Ok(())
}

#[tokio::test]
async fn fails_naming_the_missing_field_when_the_saved_section_is_incomplete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccess_key_id=AKIAIOSFODNN7EXAMPLE\n",
    )?;

    // When
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Aws)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "missing required credential: secret_access_key");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_credentials_file_cannot_be_parsed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(directory.path().join("credentials"), "[AWS\naccess_key_id")?;

    // When
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Aws)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid credentials file format");
    Ok(())
}

#[tokio::test]
async fn creates_the_data_directory_when_it_does_not_exist() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    drop(ProviderCredentials::load(&directory.path().join("nested"), CloudProviderName::Aws).await);

    // Then
    assert!(directory.path().join("nested").is_dir());
    Ok(())
}
