use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;

#[test]
fn carves_the_first_64_bit_block_when_the_index_is_zero() -> StdResult<(), Box<dyn StdError>> {
    // When
    let subnet_block = carve_ipv6_subnet("2a05:d012:abc:de00::/56", 0)?;

    // Then
    assert_eq!(subnet_block, "2a05:d012:abc:de00::/64");
    Ok(())
}

#[test]
fn carves_the_block_numbered_by_the_index_when_the_index_is_not_zero()
-> StdResult<(), Box<dyn StdError>> {
    // When
    let subnet_block = carve_ipv6_subnet("2a05:d012:abc:de00::/56", 3)?;

    // Then
    assert_eq!(subnet_block, "2a05:d012:abc:de03::/64");
    Ok(())
}

#[test]
fn fails_when_the_range_has_no_prefix_length() {
    // When
    let message = carve_ipv6_subnet("2a05:d012:abc:de00::", 0)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid IPv6 CIDR block 2a05:d012:abc:de00::");
}

#[test]
fn fails_when_the_address_of_the_range_is_not_ipv6() {
    // When
    let message = carve_ipv6_subnet("10.0.0.0/16", 0)
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid IPv6 CIDR block 10.0.0.0");
}
