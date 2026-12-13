use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;
use crate::system::test_support::InMemoryFileSystem;

#[test]
fn reads_the_session_when_the_file_is_valid_json() {
    // When
    let session = parse_session(
        r#"{"instance_id":"i-0123456789abcdef0","provider":"AWS","region":"eu-west-3","public_ip_v4":"203.0.113.10","public_ip_v6":null}"#,
        Path::new("/state/session.json"),
    );

    // Then
    assert_eq!(
        session,
        Some(PersistedSession {
            instance_id: "i-0123456789abcdef0".to_string(),
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: None,
        })
    );
}

#[test]
fn ignores_the_session_when_the_file_is_not_json() {
    // When
    let session = parse_session("{not json", Path::new("/state/session.json"));

    // Then
    assert_eq!(session, None);
}

fn build_session() -> PersistedSession {
    PersistedSession {
        instance_id: "i-0123456789abcdef0".to_string(),
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
    }
}

#[test]
fn reads_back_the_same_session_when_one_was_written() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let files = InMemoryFileSystem::new();
    write_session_to(&files, Path::new("/state/session.json"), &build_session())?;

    // When
    let session = read_session_from(&files, Path::new("/state/session.json"));

    // Then
    assert_eq!(session, Some(build_session()));
    Ok(())
}

#[test]
fn reads_no_session_when_the_file_is_missing() {
    // Given
    let files = InMemoryFileSystem::new();

    // When
    let session = read_session_from(&files, Path::new("/state/session.json"));

    // Then
    assert_eq!(session, None);
}

#[test]
fn reads_no_session_when_the_file_is_not_json() {
    // Given
    let files = InMemoryFileSystem::new().with_file("/state/session.json", "{not json");

    // When
    let session = read_session_from(&files, Path::new("/state/session.json"));

    // Then
    assert_eq!(session, None);
}

#[test]
fn fails_to_write_when_the_file_system_is_read_only() {
    // Given
    let files = InMemoryFileSystem::new().read_only();

    // When
    let message = write_session_to(&files, Path::new("/state/session.json"), &build_session())
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "failed to write /state/session.json");
}

#[test]
fn removes_the_file_when_clearing_a_written_session() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let files = InMemoryFileSystem::new();
    write_session_to(&files, Path::new("/state/session.json"), &build_session())?;

    // When
    clear_session_at(&files, Path::new("/state/session.json"))?;

    // Then
    assert_eq!(files.content_of("/state/session.json"), None);
    Ok(())
}

#[test]
fn succeeds_when_clearing_a_session_that_was_never_written() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let files = InMemoryFileSystem::new();

    // When
    clear_session_at(&files, Path::new("/state/session.json"))?;

    // Then
    assert_eq!(files.content_of("/state/session.json"), None);
    Ok(())
}

#[test]
fn session_file_is_private_when_written() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let files = InMemoryFileSystem::new();

    // When
    write_session_to(&files, Path::new("/state/session.json"), &build_session())?;

    // Then
    assert!(files.is_private("/state/session.json"));
    Ok(())
}
