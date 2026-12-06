use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, ProviderCredentials};
use byocvpn_core::cloud_provider::CloudProviderName;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::build_gcp_credentials;

#[tokio::test]
async fn is_absent_when_nothing_was_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;

    // When
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Gcp).await?;

    // Then
    assert_eq!(identity.map(|identity| identity.account_id), None);
    Ok(())
}

#[tokio::test]
async fn returns_the_account_that_was_resolved_when_the_credentials_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_gcp_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Gcp).await?;

    // Then
    assert_eq!(
        identity.map(|identity| identity.account_id),
        Some("byocvpn-project".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn is_absent_when_the_credentials_were_written_without_an_account()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccess_key_id=AKIAIOSFODNN7EXAMPLE\nsecret_access_key=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n",
    )?;

    // When
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Aws).await?;

    // Then
    assert_eq!(identity.map(|identity| identity.account_id), None);
    Ok(())
}

#[tokio::test]
async fn is_absent_when_the_verification_time_cannot_be_read() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccount_id=123456789012\nverified_at=yesterday\n",
    )?;

    // When
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Aws).await?;

    // Then
    assert_eq!(identity.map(|identity| identity.account_id), None);
    Ok(())
}

#[tokio::test]
async fn returns_the_account_and_time_written_in_the_file() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[AWS]\naccount_id=123456789012\nverified_at=2026-12-06T10:00:00Z\n",
    )?;

    // When
    let identity =
        ProviderCredentials::load_identity(directory.path(), CloudProviderName::Aws).await?;

    // Then
    assert_eq!(
        identity.map(|identity| (identity.account_id, identity.verified_at.to_string())),
        Some((
            "123456789012".to_string(),
            "2026-12-06T10:00:00Z".to_string()
        ))
    );
    Ok(())
}
