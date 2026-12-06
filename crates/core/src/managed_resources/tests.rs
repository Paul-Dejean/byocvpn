use std::{collections::HashMap, error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;

#[test]
fn default_namespace_is_byocvpn() {
    // When
    let namespace = ResourceNamespace::default();

    // Then
    assert_eq!(namespace.as_str(), "byocvpn");
}

#[test]
fn builds_the_resource_name_from_the_namespace_and_the_suffix() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let namespace = ResourceNamespace::new("byocvpn-e2e")?;

    // When
    let resource_name = namespace.build_resource_name("vpc");

    // Then
    assert_eq!(resource_name, "byocvpn-e2e-vpc");
    Ok(())
}

#[test]
fn tags_resources_as_created_by_the_namespace() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let namespace = ResourceNamespace::new("byocvpn-e2e")?;

    // When
    let tags = namespace.build_managed_tags();

    // Then
    assert_eq!(
        tags,
        HashMap::from([("created-by".to_string(), "byocvpn-e2e".to_string())])
    );
    Ok(())
}

#[test]
fn accepts_a_name_of_lowercase_letters_digits_and_hyphens() {
    // When
    let namespace = ResourceNamespace::new("team2-e2e").map(|namespace| namespace.to_string());

    // Then
    assert_eq!(
        namespace.map_err(|error| error.to_string()),
        Ok("team2-e2e".to_string())
    );
}

#[test]
fn rejects_an_empty_name() {
    // When
    let message = ResourceNamespace::new("")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid value for namespace: it must not be empty");
}

#[test]
fn rejects_a_name_longer_than_24_characters() {
    // When
    let message = ResourceNamespace::new("abcdefghijklmnopqrstuvwxy")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for namespace: it must be at most 24 characters long"
    );
}

#[test]
fn accepts_a_name_of_24_characters() {
    // When
    let namespace =
        ResourceNamespace::new("abcdefghijklmnopqrstuvwx").map(|namespace| namespace.to_string());

    // Then
    assert_eq!(
        namespace.map_err(|error| error.to_string()),
        Ok("abcdefghijklmnopqrstuvwx".to_string())
    );
}

#[test]
fn rejects_a_name_that_starts_with_a_digit() {
    // When
    let message = ResourceNamespace::new("2fast")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for namespace: it must start with a lowercase letter"
    );
}

#[test]
fn rejects_a_name_that_ends_with_a_hyphen() {
    // When
    let message = ResourceNamespace::new("byocvpn-")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for namespace: it must not end with a hyphen"
    );
}

#[test]
fn rejects_a_name_with_an_uppercase_letter() {
    // When
    let message = ResourceNamespace::new("byocVpn")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for namespace: it may only contain lowercase letters, digits and hyphens"
    );
}

#[test]
fn rejects_a_name_with_a_path_separator() {
    // When
    let message = ResourceNamespace::new("byocvpn/../etc")
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "invalid value for namespace: it may only contain lowercase letters, digits and hyphens"
    );
}
