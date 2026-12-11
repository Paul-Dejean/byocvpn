use std::{
    collections::BTreeMap, error::Error as StdError, result::Result as StdResult, sync::Arc,
};

use byocvpn_core::{
    managed_resources::ResourceNamespace,
    storage::{
        credentials::{CredentialStore, StoredCredentials},
        storage_layout::locate_user_data_directory,
    },
};
use jiff::civil::date;
use pretty_assertions::{assert_eq, assert_ne};
use serde_json::{Value, from_value, json};

use super::*;
use crate::{
    auth::ClientSecretTokenSource, credentials::AzureCredentials, endpoints::AzureEndpoints,
};

fn build_small_sku(
    name: &str,
    overrides: &[(&str, &str)],
    restriction_types: &[&str],
) -> StdResult<ResourceSku, Box<dyn StdError>> {
    let mut capabilities = BTreeMap::from([
        ("vCPUs", "2"),
        ("MemoryGB", "1"),
        ("HyperVGenerations", "V1,V2"),
        ("CpuArchitectureType", "x64"),
        ("LowPriorityCapable", "True"),
    ]);
    capabilities.extend(overrides.iter().copied());
    let capabilities: Vec<Value> = capabilities
        .iter()
        .map(|(capability_name, value)| json!({ "name": capability_name, "value": value }))
        .collect();
    let restrictions: Vec<Value> = restriction_types
        .iter()
        .map(|restriction_type| json!({ "type": restriction_type }))
        .collect();
    Ok(from_value(json!({
        "resourceType": "virtualMachines",
        "name": name,
        "capabilities": capabilities,
        "restrictions": restrictions,
    }))?)
}

fn build_x64_size(name: &str) -> VmSize {
    VmSize {
        name: name.to_string(),
        architecture: ImageArchitecture::X64,
    }
}

async fn build_live_client() -> StdResult<AzureClient, Box<dyn StdError>> {
    let credentials = AzureCredentials::from_store(
        &CredentialStore::open_in(&locate_user_data_directory(&ResourceNamespace::default())?)
            .await?,
    )?;
    let token_source = ClientSecretTokenSource::new(
        &credentials.tenant_id,
        &credentials.application_id,
        &credentials.secret_value,
    )?;
    Ok(AzureClient::new(
        Arc::new(token_source),
        credentials.subscription_id,
        AzureEndpoints::default(),
    )?)
}

#[test]
fn leaves_out_the_size_when_it_is_blocked_for_the_subscription_in_the_location()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_B1s", &[], &["Location", "Zone"])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn keeps_the_size_when_only_some_zones_are_restricted() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [build_small_sku("Standard_B2ats_v2", &[], &["Zone"])?];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ats_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_has_less_than_one_gigabyte_of_memory()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_B1ls", &[("MemoryGB", "0.5")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_has_more_than_eight_gigabytes_of_memory()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_E2s_v5", &[("MemoryGB", "16")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_cannot_boot_a_generation_two_image()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_A1_v2", &[("HyperVGenerations", "V1")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_has_more_than_two_vcpus() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_D4s_v5", &[("vCPUs", "4")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_is_a_confidential_computing_size() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let resource_skus = [
        build_small_sku(
            "Standard_DC2as_v5",
            &[("ConfidentialComputingType", "SNP")],
            &[],
        )?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn leaves_out_the_size_when_its_cpu_architecture_has_no_image() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let resource_skus = [
        build_small_sku("Standard_X1", &[("CpuArchitectureType", "riscv")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn selects_the_size_with_the_arm_image_when_its_cpu_is_arm() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [build_small_sku(
        "Standard_B2pts_v2",
        &[("CpuArchitectureType", "Arm64")],
        &[],
    )?];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(
        candidates,
        [VmSize {
            name: "Standard_B2pts_v2".to_string(),
            architecture: ImageArchitecture::Arm64,
        }]
    );
    Ok(())
}

#[test]
fn leaves_out_the_size_when_spot_is_wanted_and_the_size_is_not_spot_capable()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_B1s", &[("LowPriorityCapable", "False")], &[])?,
        build_small_sku("Standard_B2ats_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::Spot, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ats_v2")]);
    Ok(())
}

#[test]
fn keeps_the_size_that_is_not_spot_capable_when_on_demand_is_wanted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_B1s", &[("LowPriorityCapable", "False")], &[])?,
        build_small_sku("Standard_B2ats_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(
        candidates,
        [
            build_x64_size("Standard_B1s"),
            build_x64_size("Standard_B2ats_v2")
        ]
    );
    Ok(())
}

#[test]
fn leaves_out_the_size_when_it_retires_within_a_year() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [
        build_small_sku("Standard_Old", &[("RetirementDateUtc", "6/30/2027")], &[])?,
        build_small_sku("Standard_B2ts_v2", &[], &[])?,
    ];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B2ts_v2")]);
    Ok(())
}

#[test]
fn keeps_the_size_when_it_retires_in_more_than_a_year() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let resource_skus = [build_small_sku(
        "Standard_B1s",
        &[("RetirementDateUtc", "11/15/2028")],
        &[],
    )?];

    // When
    let candidates = select_candidates(&resource_skus, CapacityMode::OnDemand, date(2026, 11, 29));

    // Then
    assert_eq!(candidates, [build_x64_size("Standard_B1s")]);
    Ok(())
}

#[test]
fn ranks_the_cheapest_size_first_when_every_candidate_has_a_public_price() {
    // Given
    let candidates = vec![
        build_x64_size("Standard_D2s_v3"),
        build_x64_size("Standard_B2ts_v2"),
        build_x64_size("Standard_B2pts_v2"),
    ];
    let hourly_rates = HashMap::from([
        ("Standard_D2s_v3".to_string(), 0.096),
        ("Standard_B2ts_v2".to_string(), 0.0104),
        ("Standard_B2pts_v2".to_string(), 0.0084),
    ]);

    // When
    let ranked = rank_candidates(candidates, &hourly_rates);

    // Then
    assert_eq!(
        ranked,
        [
            build_x64_size("Standard_B2pts_v2"),
            build_x64_size("Standard_B2ts_v2"),
            build_x64_size("Standard_D2s_v3"),
        ]
    );
}

#[test]
fn ranks_the_size_by_its_reference_rate_when_it_has_no_public_price() {
    // Given
    let candidates = vec![
        build_x64_size("Standard_D2ls_v5"),
        build_x64_size("Standard_B2ats_v2"),
    ];
    let hourly_rates = HashMap::from([("Standard_D2ls_v5".to_string(), 0.097)]);

    // When
    let ranked = rank_candidates(candidates, &hourly_rates);

    // Then
    assert_eq!(
        ranked,
        [
            build_x64_size("Standard_B2ats_v2"),
            build_x64_size("Standard_D2ls_v5"),
        ]
    );
}

#[test]
fn drops_the_size_when_it_has_neither_a_public_price_nor_a_reference_rate() {
    // Given
    let candidates = vec![
        build_x64_size("Standard_Unknown"),
        build_x64_size("Standard_D2ls_v5"),
    ];
    let hourly_rates = HashMap::from([("Standard_D2ls_v5".to_string(), 0.097)]);

    // When
    let ranked = rank_candidates(candidates, &hourly_rates);

    // Then
    assert_eq!(ranked, [build_x64_size("Standard_D2ls_v5")]);
}

#[test]
fn keeps_only_the_six_cheapest_sizes_when_more_candidates_are_priced() {
    // Given
    let candidates = vec![
        build_x64_size("Standard_S0"),
        build_x64_size("Standard_S1"),
        build_x64_size("Standard_S2"),
        build_x64_size("Standard_S3"),
        build_x64_size("Standard_S4"),
        build_x64_size("Standard_S5"),
        build_x64_size("Standard_S6"),
    ];
    let hourly_rates = HashMap::from([
        ("Standard_S0".to_string(), 0.07),
        ("Standard_S1".to_string(), 0.06),
        ("Standard_S2".to_string(), 0.05),
        ("Standard_S3".to_string(), 0.04),
        ("Standard_S4".to_string(), 0.03),
        ("Standard_S5".to_string(), 0.02),
        ("Standard_S6".to_string(), 0.01),
    ]);

    // When
    let ranked = rank_candidates(candidates, &hourly_rates);

    // Then
    assert_eq!(
        ranked,
        [
            build_x64_size("Standard_S6"),
            build_x64_size("Standard_S5"),
            build_x64_size("Standard_S4"),
            build_x64_size("Standard_S3"),
            build_x64_size("Standard_S2"),
            build_x64_size("Standard_S1"),
        ]
    );
}

#[test]
fn reference_sizes_leave_out_the_size_without_a_spot_offer_when_spot_is_wanted() {
    // When
    let reference_sizes = build_reference_sizes(CapacityMode::Spot);

    // Then
    assert_eq!(
        reference_sizes,
        [
            build_x64_size("Standard_B2ats_v2"),
            build_x64_size("Standard_B2ts_v2"),
            build_x64_size("Standard_F1als_v7"),
            build_x64_size("Standard_D2als_v6"),
            build_x64_size("Standard_D2ls_v5"),
            build_x64_size("Standard_D2s_v3"),
        ]
    );
}

#[tokio::test]
#[ignore = "reads the saved Azure credentials and queries Azure and the public price list"]
async fn live_lookup_finds_a_usable_size_when_on_demand_is_wanted_in_westeurope()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let client = build_live_client().await?;

    // When
    let vm_sizes = look_up_ranked_sizes(&client, "westeurope", CapacityMode::OnDemand).await?;

    // Then
    assert_ne!(vm_sizes, Vec::new());
    Ok(())
}

#[tokio::test]
#[ignore = "reads the saved Azure credentials and queries Azure and the public price list"]
async fn live_lookup_finds_a_usable_size_when_spot_is_wanted_in_westeurope()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let client = build_live_client().await?;

    // When
    let vm_sizes = look_up_ranked_sizes(&client, "westeurope", CapacityMode::Spot).await?;

    // Then
    assert_ne!(vm_sizes, Vec::new());
    Ok(())
}

#[tokio::test]
#[ignore = "reads the saved Azure credentials and queries Azure and the public price list"]
async fn live_lookup_finds_a_usable_size_when_on_demand_is_wanted_in_westus()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let client = build_live_client().await?;

    // When
    let vm_sizes = look_up_ranked_sizes(&client, "westus", CapacityMode::OnDemand).await?;

    // Then
    assert_ne!(vm_sizes, Vec::new());
    Ok(())
}

#[tokio::test]
#[ignore = "reads the saved Azure credentials and queries Azure and the public price list"]
async fn live_lookup_finds_a_usable_size_when_spot_is_wanted_in_westus()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let client = build_live_client().await?;

    // When
    let vm_sizes = look_up_ranked_sizes(&client, "westus", CapacityMode::Spot).await?;

    // Then
    assert_ne!(vm_sizes, Vec::new());
    Ok(())
}
