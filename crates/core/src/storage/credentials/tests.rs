#![cfg(unix)]

use std::{
    error::Error as StdError, fs::metadata, os::unix::fs::PermissionsExt,
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;

#[tokio::test]
async fn credentials_file_is_owner_only_when_saved() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let home = tempdir()?;
    let data_directory = home.path().join(".byocvpn");
    let mut store = CredentialStore::open_in(&data_directory).await?;
    store.set("ORACLE", "fingerprint", "3f:9a:27");

    // When
    store.save()?;

    // Then
    assert_eq!(
        metadata(data_directory.join("credentials"))?
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    Ok(())
}

#[tokio::test]
async fn data_directory_is_owner_only_when_the_store_is_opened() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let home = tempdir()?;
    let data_directory = home.path().join(".byocvpn");

    // When
    CredentialStore::open_in(&data_directory).await?;

    // Then
    assert_eq!(
        metadata(&data_directory)?.permissions().mode() & 0o777,
        0o700
    );
    Ok(())
}

#[tokio::test]
async fn saved_values_are_read_back_when_the_store_is_reopened() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let home = tempdir()?;
    let data_directory = home.path().join(".byocvpn");
    let mut store = CredentialStore::open_in(&data_directory).await?;
    store.set("ORACLE", "fingerprint", "3f:9a:27");
    store.save()?;

    // When
    let reopened = CredentialStore::open_in(&data_directory).await?;

    // Then
    assert_eq!(reopened.get("ORACLE", "fingerprint"), Some("3f:9a:27"));
    Ok(())
}
