use pretty_assertions::assert_eq;

use super::*;

#[test]
fn never_selects_the_connected_server_when_its_idle_time_has_expired()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let entries = [LedgerEntry {
        idle_since: Some("2026-01-01T01:00:00Z".parse()?),
        ..build_ledger_entry()
    }];

    // When
    let expired = select_idle_expired(
        &entries,
        Some("i-0123456789abcdef0"),
        SignedDuration::from_mins(10),
        "2026-01-01T05:00:00Z".parse()?,
    );

    // Then
    assert_eq!(expired, Vec::<&LedgerEntry>::new());
    Ok(())
}

#[test]
fn never_selects_a_server_that_has_no_idle_time() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let entries = [build_ledger_entry()];

    // When
    let expired = select_idle_expired(
        &entries,
        None,
        SignedDuration::from_mins(10),
        "2026-01-01T05:00:00Z".parse()?,
    );

    // Then
    assert_eq!(expired, Vec::<&LedgerEntry>::new());
    Ok(())
}
