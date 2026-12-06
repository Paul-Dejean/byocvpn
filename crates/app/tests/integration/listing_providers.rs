use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, ProviderCredentials, StoredCredentialsProviderFactory};
use byocvpn_core::{cloud_provider::CloudProviderName, provider_factory::ProviderFactory};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{
    build_aws_credentials, build_azure_credentials, build_gcp_credentials,
    build_oracle_credentials, script_aws_account,
};

#[tokio::test]
async fn lists_no_provider_when_nothing_was_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let configured = factory.list_configured().await?;

    // Then
    assert_eq!(configured, []);
    Ok(())
}

#[tokio::test]
async fn lists_the_providers_whose_credentials_were_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let configured = factory.list_configured().await?;

    // Then
    assert_eq!(
        configured,
        [CloudProviderName::Azure, CloudProviderName::Oracle]
    );
    Ok(())
}

#[tokio::test]
async fn lists_all_four_providers_when_all_were_saved() -> StdResult<(), Box<dyn StdError>> {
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
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    build_gcp_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let configured = factory.list_configured().await?;

    // Then
    assert_eq!(
        configured,
        [
            CloudProviderName::Aws,
            CloudProviderName::Azure,
            CloudProviderName::Gcp,
            CloudProviderName::Oracle
        ]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_provider_whose_saved_section_is_incomplete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccess_key_id=AKIAIOSFODNN7EXAMPLE\n",
    )?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let configured = factory.list_configured().await?;

    // Then
    assert_eq!(configured, []);
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_provider_whose_credentials_were_deleted() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    ProviderCredentials::delete(directory.path(), CloudProviderName::Azure).await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let configured = factory.list_configured().await?;

    // Then
    assert_eq!(configured, []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_credentials_file_cannot_be_parsed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(directory.path().join("credentials"), "[AWS\naccess_key_id")?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let message = factory
        .list_configured()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid credentials file format");
    Ok(())
}

#[tokio::test]
async fn requires_at_least_one_provider_when_nothing_was_saved() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let message = factory
        .require_configured()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "no cloud provider credentials found; add your credentials in the desktop app first"
    );
    Ok(())
}
