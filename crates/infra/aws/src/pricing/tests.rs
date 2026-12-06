use pretty_assertions::assert_eq;

use super::*;

#[test]
fn selects_the_dearest_zone_when_zones_have_different_spot_prices() {
    // When
    let spot_price = select_highest_spot_price(["0.0031", "0.0044", "0.0038"].into_iter());

    // Then
    assert_eq!(spot_price, Some(0.0044));
}

#[test]
fn skips_the_zone_when_its_spot_price_is_unreadable() {
    // When
    let spot_price = select_highest_spot_price(["not a price", "0.0031"].into_iter());

    // Then
    assert_eq!(spot_price, Some(0.0031));
}

#[test]
fn selects_no_spot_price_when_no_zone_reports_one() {
    // When
    let spot_price = select_highest_spot_price([].into_iter());

    // Then
    assert_eq!(spot_price, None);
}
