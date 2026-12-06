use std::{error::Error as StdError, path::Path, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;

#[test]
fn data_directory_is_dot_byocvpn_in_the_home_directory_by_default() {
    // When
    let data_directory =
        locate_data_directory(Path::new("/home/paul"), &ResourceNamespace::default());

    // Then
    assert_eq!(data_directory, Path::new("/home/paul/.byocvpn"));
}

#[test]
fn data_directory_is_named_after_the_namespace_when_one_is_set() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let namespace = ResourceNamespace::new("byocvpn-e2e")?;

    // When
    let data_directory = locate_data_directory(Path::new("/home/paul"), &namespace);

    // Then
    assert_eq!(data_directory, Path::new("/home/paul/.byocvpn-e2e"));
    Ok(())
}
