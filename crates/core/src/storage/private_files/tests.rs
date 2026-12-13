#![cfg(unix)]

use std::{
    error::Error as StdError,
    fs::{Permissions, create_dir, metadata, read_to_string, set_permissions, write},
    os::unix::fs::PermissionsExt,
    result::Result as StdResult,
};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;

#[test]
fn file_is_owner_only_when_created() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let path = directory.path().join("credentials");

    // When
    write_private_file(&path, b"secret")?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o600);
    Ok(())
}

#[test]
fn existing_file_is_tightened_when_rewritten() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let path = directory.path().join("credentials");
    write(&path, "old")?;
    set_permissions(&path, Permissions::from_mode(0o644))?;

    // When
    write_private_file(&path, b"new")?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o600);
    Ok(())
}

#[test]
fn file_holds_only_the_new_contents_when_rewritten() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let path = directory.path().join("credentials");
    write(&path, "a much longer previous content")?;

    // When
    write_private_file(&path, b"new")?;

    // Then
    assert_eq!(read_to_string(&path)?, "new");
    Ok(())
}

#[tokio::test]
async fn directory_is_owner_only_when_created() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let parent = tempdir()?;
    let path = parent.path().join("data");

    // When
    create_private_directory(&path).await?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o700);
    Ok(())
}

#[tokio::test]
async fn existing_directory_is_tightened_when_created_again() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let parent = tempdir()?;
    let path = parent.path().join("data");
    create_dir(&path)?;
    set_permissions(&path, Permissions::from_mode(0o755))?;

    // When
    create_private_directory(&path).await?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o700);
    Ok(())
}

#[test]
fn directory_is_owner_only_when_created_blocking() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let parent = tempdir()?;
    let path = parent.path().join("data");

    // When
    create_private_directory_blocking(&path)?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o700);
    Ok(())
}

#[test]
fn existing_directory_is_tightened_when_created_again_blocking() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let parent = tempdir()?;
    let path = parent.path().join("data");
    create_dir(&path)?;
    set_permissions(&path, Permissions::from_mode(0o755))?;

    // When
    create_private_directory_blocking(&path)?;

    // Then
    assert_eq!(metadata(&path)?.permissions().mode() & 0o777, 0o700);
    Ok(())
}
