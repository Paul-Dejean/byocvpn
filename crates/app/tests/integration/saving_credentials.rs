use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::cloud_provider::CloudProviderName;
use byocvpn_infra_test_support::ScriptedHttpServer;
use byocvpn_oracle::OracleCredentials;
use pretty_assertions::assert_eq;
use serde_json::{json, to_value};
use tempfile::tempdir;

use crate::support::{
    build_aws_credentials, build_azure_credentials, build_gcp_credentials,
    build_oracle_credentials, script_aws_account,
};

#[tokio::test]
async fn returns_the_subscription_as_the_account_when_azure_credentials_are_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    let identity = build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // Then
    assert_eq!(identity.account_id, "11111111-2222-3333-4444-555555555555");
    Ok(())
}

#[tokio::test]
async fn returns_the_project_as_the_account_when_gcp_credentials_are_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    let identity = build_gcp_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // Then
    assert_eq!(identity.account_id, "byocvpn-project");
    Ok(())
}

#[tokio::test]
async fn returns_the_tenancy_as_the_account_when_oracle_credentials_are_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    let identity = build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // Then
    assert_eq!(identity.account_id, "ocid1.tenancy.oc1..tenancy");
    Ok(())
}

#[tokio::test]
async fn returns_the_account_aws_reports_when_aws_credentials_are_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    script_aws_account(&server);

    // When
    let identity = build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await?;

    // Then
    assert_eq!(identity.account_id, "123456789012");
    Ok(())
}

#[tokio::test]
async fn fails_with_the_reason_of_aws_when_aws_rejects_the_keys() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>InvalidClientTokenId</Code><Message>The security token included in the request is invalid.</Message></Error></ErrorResponse>",
    );

    // When
    let message = build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "sts:GetCallerIdentity rejected with InvalidClientTokenId: The security token included in the request is invalid."
    );
    Ok(())
}

#[tokio::test]
async fn stores_nothing_when_aws_rejects_the_keys() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>InvalidClientTokenId</Code><Message>The security token included in the request is invalid.</Message></Error></ErrorResponse>",
    );

    // When
    drop(
        build_aws_credentials()
            .save(
                directory.path(),
                &CloudEndpoints::rooted_at(&server.get_url()),
            )
            .await,
    );

    // Then
    let message = ProviderCredentials::load(directory.path(), CloudProviderName::Aws)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());
    assert_eq!(message, "missing required credential: access_key_id");
    Ok(())
}

#[tokio::test]
async fn keeps_the_credentials_of_the_other_providers_when_one_is_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // Then
    let azure_credentials =
        ProviderCredentials::load(directory.path(), CloudProviderName::Azure).await?;
    assert_eq!(
        to_value(&azure_credentials)?,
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
async fn replaces_the_credentials_of_the_provider_when_it_is_saved_again()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    ProviderCredentials::Oracle(OracleCredentials {
        tenancy_ocid: "ocid1.tenancy.oc1..other".to_string(),
        user_ocid: "ocid1.user.oc1..other".to_string(),
        fingerprint: "aa:bb".to_string(),
        private_key_pem: "-----BEGIN PRIVATE KEY-----\nOTHER\n-----END PRIVATE KEY-----"
            .to_string(),
        region: "us-ashburn-1".to_string(),
    })
    .save(directory.path(), &CloudEndpoints::default())
    .await?;

    // Then
    let credentials =
        ProviderCredentials::load(directory.path(), CloudProviderName::Oracle).await?;
    assert_eq!(
        to_value(&credentials)?,
        json!({
            "provider": "ORACLE",
            "tenancyOcid": "ocid1.tenancy.oc1..other",
            "userOcid": "ocid1.user.oc1..other",
            "fingerprint": "aa:bb",
            "privateKeyPem": "-----BEGIN PRIVATE KEY-----\nOTHER\n-----END PRIVATE KEY-----",
            "region": "us-ashburn-1"
        })
    );
    Ok(())
}
