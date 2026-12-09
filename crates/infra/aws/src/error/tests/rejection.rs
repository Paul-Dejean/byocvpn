use pretty_assertions::assert_eq;

use super::*;

#[test]
fn shows_the_code_and_the_message_when_the_cloud_gives_both() {
    // When
    let description = describe_rejection(Some("AuthFailure"), Some("Not allowed"), 401);

    // Then
    assert_eq!(description, "AuthFailure: Not allowed");
}

#[test]
fn shows_the_code_and_the_http_status_when_the_cloud_gives_no_message() {
    // When
    let description = describe_rejection(Some("AuthFailure"), None, 401);

    // Then
    assert_eq!(description, "AuthFailure (HTTP 401)");
}

#[test]
fn shows_the_http_status_and_the_message_when_the_cloud_gives_no_code() {
    // When
    let description = describe_rejection(None, Some("Not allowed"), 401);

    // Then
    assert_eq!(description, "HTTP 401: Not allowed");
}

#[test]
fn shows_only_the_http_status_when_the_cloud_gives_neither() {
    // When
    let description = describe_rejection(None, None, 401);

    // Then
    assert_eq!(description, "HTTP 401");
}
