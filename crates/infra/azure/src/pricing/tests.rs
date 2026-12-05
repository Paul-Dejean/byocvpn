use pretty_assertions::assert_eq;

use super::*;

fn build_item(product_name: &str, sku_name: &str, retail_price: f64) -> RetailPriceItem {
    RetailPriceItem {
        retail_price,
        product_name: product_name.to_string(),
        sku_name: sku_name.to_string(),
        unit_of_measure: "1 Hour".to_string(),
        arm_sku_name: "Standard_B2ats_v2".to_string(),
        tier_minimum_units: 0.0,
    }
}

fn build_basv2_items() -> Vec<RetailPriceItem> {
    vec![
        build_item("Virtual Machines Basv2 Series", "B2ats v2", 0.0094),
        build_item("Virtual Machines Basv2 Series", "B2ats v2 Spot", 0.00846),
        build_item(
            "Virtual Machines Basv2 Series",
            "B2ats v2 Low Priority",
            0.00744,
        ),
        build_item("Virtual Machines Basv2 Series Windows", "B2ats v2", 0.0198),
        build_item(
            "Virtual Machines Basv2 Series Windows",
            "B2ats v2 Spot",
            0.00213,
        ),
        build_item("Basv2 Series Cloud Services", "B2ats v2", 0.002),
    ]
}

#[test]
fn selects_the_regular_linux_price_when_the_rate_is_on_demand() {
    // Given
    let items = build_basv2_items();

    // When
    let hourly_rate = select_linux_hourly_rate(&items, CapacityMode::OnDemand);

    // Then
    assert_eq!(hourly_rate, Some(0.0094));
}

#[test]
fn selects_the_linux_spot_price_when_the_rate_is_spot() {
    // Given
    let items = build_basv2_items();

    // When
    let hourly_rate = select_linux_hourly_rate(&items, CapacityMode::Spot);

    // Then
    assert_eq!(hourly_rate, Some(0.00846));
}

#[test]
fn selects_no_spot_rate_when_the_size_has_no_spot_price() {
    // Given
    let items = vec![build_item("Virtual Machines BS Series", "B1s", 0.0104)];

    // When
    let hourly_rate = select_linux_hourly_rate(&items, CapacityMode::Spot);

    // Then
    assert_eq!(hourly_rate, None);
}

#[test]
fn groups_the_rates_by_vm_size_when_the_items_cover_several_sizes() {
    // Given
    let mut items = build_basv2_items();
    items.push(RetailPriceItem {
        arm_sku_name: "Standard_F1als_v7".to_string(),
        ..build_item("Virtual Machines Falsv7 Series", "F1als v7", 0.071)
    });

    // When
    let hourly_rates = group_linux_hourly_rates(&items, CapacityMode::OnDemand);

    // Then
    assert_eq!(
        hourly_rates,
        HashMap::from([
            ("Standard_B2ats_v2".to_string(), 0.0094),
            ("Standard_F1als_v7".to_string(), 0.071),
        ])
    );
}

#[test]
fn price_filter_names_every_size_when_several_sizes_are_requested() {
    // When
    let filter = build_vm_sizes_filter("westus", &["Standard_B2pts_v2", "Standard_F1als_v7"]);

    // Then
    assert_eq!(
        filter,
        "serviceName eq 'Virtual Machines' and armRegionName eq 'westus' and priceType eq 'Consumption' and (armSkuName eq 'Standard_B2pts_v2' or armSkuName eq 'Standard_F1als_v7')"
    );
}
