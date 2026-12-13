#![cfg(unix)]

use std::{
    error::Error as StdError, fs::metadata, os::unix::fs::PermissionsExt,
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;

#[test]
fn store_file_is_owner_only_when_modified() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let home = tempdir()?;
    let data_directory = home.path().join(".byocvpn");
    let store = JsonFileStore::<Vec<String>>::open_in(&data_directory, "ledger.json")?;

    // When
    store.modify(|entries| entries.push("i-0123456789abcdef0".to_string()));

    // Then
    assert_eq!(
        metadata(data_directory.join("ledger.json"))?
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    Ok(())
}

#[test]
fn data_directory_is_owner_only_when_the_store_is_opened() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let home = tempdir()?;
    let data_directory = home.path().join(".byocvpn");

    // When
    JsonFileStore::<Vec<String>>::open_in(&data_directory, "ledger.json")?;

    // Then
    assert_eq!(
        metadata(&data_directory)?.permissions().mode() & 0o777,
        0o700
    );
    Ok(())
}
