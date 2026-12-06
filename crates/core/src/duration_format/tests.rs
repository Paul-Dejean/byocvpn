use pretty_assertions::assert_eq;

use super::*;

#[test]
fn formats_as_zero_seconds_when_the_duration_is_zero() {
    // When
    let formatted = format_duration_compact(Duration::ZERO);

    // Then
    assert_eq!(formatted, "0s");
}

#[test]
fn skips_the_units_that_are_zero_when_the_duration_has_gaps() {
    // When
    let formatted = format_duration_compact(Duration::from_secs(7203));

    // Then
    assert_eq!(formatted, "2h 3s");
}

#[test]
fn formats_days_hours_minutes_and_seconds_when_every_unit_is_present() {
    // When
    let formatted = format_duration_compact(Duration::from_secs(104_829));

    // Then
    assert_eq!(formatted, "1d 5h 7m 9s");
}
