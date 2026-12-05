use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;

#[cfg(debug_assertions)]
#[test]
fn listens_on_the_loopback_development_port_when_built_for_debug()
-> StdResult<(), Box<dyn StdError>> {
    // When
    let address = get_relay_address();

    // Then
    assert_eq!(address, "127.0.0.1:61821".parse::<SocketAddr>()?);
    Ok(())
}

#[cfg(not(debug_assertions))]
#[test]
fn listens_on_the_loopback_release_port_when_built_for_release() -> StdResult<(), Box<dyn StdError>>
{
    // When
    let address = get_relay_address();

    // Then
    assert_eq!(address, "127.0.0.1:61820".parse::<SocketAddr>()?);
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
fn proxy_url_points_at_the_development_relay_when_built_for_debug() {
    // When
    let proxy_url = build_relay_proxy_url();

    // Then
    assert_eq!(proxy_url, "http://127.0.0.1:61821");
}

#[cfg(not(debug_assertions))]
#[test]
fn proxy_url_points_at_the_release_relay_when_built_for_release() {
    // When
    let proxy_url = build_relay_proxy_url();

    // Then
    assert_eq!(proxy_url, "http://127.0.0.1:61820");
}

#[test]
fn connect_request_names_the_target_in_the_request_line_and_the_host_header() {
    // When
    let request = build_connect_request("203.0.113.10:51820");

    // Then
    assert_eq!(
        request,
        "CONNECT 203.0.113.10:51820 HTTP/1.1\r\nHost: 203.0.113.10:51820\r\n\r\n"
    );
}

#[test]
fn is_a_successful_connect_when_the_status_is_200() {
    // When
    let is_successful =
        is_successful_connect_response(b"HTTP/1.1 200 Connection Established\r\n\r\n");

    // Then
    assert!(is_successful);
}

#[test]
fn is_not_a_successful_connect_when_the_relay_cannot_reach_the_host() {
    // When
    let is_successful = is_successful_connect_response(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");

    // Then
    assert!(!is_successful);
}

#[test]
fn is_not_a_successful_connect_when_the_relay_refuses_the_host() {
    // When
    let is_successful = is_successful_connect_response(b"HTTP/1.1 403 Forbidden\r\n\r\n");

    // Then
    assert!(!is_successful);
}

#[test]
fn is_not_a_successful_connect_when_the_response_is_empty() {
    // When
    let is_successful = is_successful_connect_response(b"");

    // Then
    assert!(!is_successful);
}
