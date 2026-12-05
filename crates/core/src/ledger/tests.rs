use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;
use serde_json::{from_str, json, to_value};

use super::*;

#[test]
fn keeps_fractional_seconds_when_reading_a_timestamp_written_by_chrono()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let json = r#"{
        "instanceId": "i-0123456789abcdef0",
        "provider": "AWS",
        "region": "eu-west-3",
        "instanceType": "t3.micro",
        "launchedAt": "2026-11-20T12:34:56.789012345Z",
        "terminatedAt": null,
        "bytesSent": 1024,
        "bytesReceived": 2048
    }"#;

    // When
    let entry: LedgerEntry = from_str(json)?;

    // Then
    assert_eq!(
        entry.launched_at,
        "2026-11-20T12:34:56.789012345Z".parse::<Timestamp>()?
    );
    Ok(())
}

#[test]
fn reads_the_idle_time_when_the_timestamp_has_whole_seconds() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let json = r#"{
        "instanceId": "i-0123456789abcdef0",
        "provider": "AWS",
        "region": "eu-west-3",
        "instanceType": "t3.micro",
        "launchedAt": "2026-11-20T12:34:56Z",
        "terminatedAt": null,
        "idleSince": "2026-11-20T13:00:00Z",
        "bytesSent": 1024,
        "bytesReceived": 2048
    }"#;

    // When
    let entry: LedgerEntry = from_str(json)?;

    // Then
    assert_eq!(
        entry.idle_since,
        Some("2026-11-20T13:00:00Z".parse::<Timestamp>()?)
    );
    Ok(())
}

#[test]
fn is_not_terminated_when_the_termination_time_is_null() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let json = r#"{
        "instanceId": "i-0123456789abcdef0",
        "provider": "AWS",
        "region": "eu-west-3",
        "instanceType": "t3.micro",
        "launchedAt": "2026-11-20T12:34:56Z",
        "terminatedAt": null,
        "bytesSent": 1024,
        "bytesReceived": 2048
    }"#;

    // When
    let entry: LedgerEntry = from_str(json)?;

    // Then
    assert_eq!(entry.terminated_at, None);
    Ok(())
}

#[test]
fn writes_timestamps_as_rfc3339_strings_when_serialized() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let entry = LedgerEntry {
        instance_id: "i-1".to_string(),
        provider: CloudProviderName::Aws,
        region: "eu-west-3".to_string(),
        capacity_mode: CapacityMode::OnDemand,
        instance_type: "t3.micro".to_string(),
        launched_at: "2026-11-20T12:34:56Z".parse()?,
        terminated_at: None,
        idle_since: Some("2026-11-20T13:00:00Z".parse()?),
        setup_complete: false,
        bytes_sent: 0,
        bytes_received: 0,
        pricing: None,
    };

    // When
    let json = to_value(&entry)?;

    // Then
    assert_eq!(
        json,
        json!({
            "instanceId": "i-1",
            "provider": "AWS",
            "region": "eu-west-3",
            "instanceType": "t3.micro",
            "capacityMode": "ON_DEMAND",
            "launchedAt": "2026-11-20T12:34:56Z",
            "terminatedAt": null,
            "idleSince": "2026-11-20T13:00:00Z",
            "setupComplete": false,
            "bytesSent": 0,
            "bytesReceived": 0,
            "pricing": null
        })
    );
    Ok(())
}
