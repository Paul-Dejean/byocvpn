use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, CloudProviderName},
    jobs::JobStep,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn provisions_an_account_in_two_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let steps = provider.get_provision_account_steps();

    // Then
    assert_eq!(
        steps,
        [
            JobStep {
                id: "setup_vcn".to_string(),
                label: "Creating home VCN".to_string(),
            },
            JobStep {
                id: "setup_igw".to_string(),
                label: "Creating internet gateway".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn enables_a_region_in_five_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let steps = provider.get_enable_region_steps("eu-paris-1");

    // Then
    assert_eq!(
        steps,
        [
            JobStep {
                id: "region_subscribe".to_string(),
                label: "Subscribing to region \u{2014} this may take several minutes".to_string(),
            },
            JobStep {
                id: "region_vcn".to_string(),
                label: "Creating regional VCN".to_string(),
            },
            JobStep {
                id: "region_igw".to_string(),
                label: "Creating regional internet gateway".to_string(),
            },
            JobStep {
                id: "region_security_list".to_string(),
                label: "Creating security list".to_string(),
            },
            JobStep {
                id: "region_subnet".to_string(),
                label: "Creating subnet".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn spawns_a_server_in_three_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let steps = provider.get_spawn_steps("eu-paris-1");

    // Then
    assert_eq!(
        steps,
        [
            JobStep {
                id: "setup_network".to_string(),
                label: "Verifying network infrastructure".to_string(),
            },
            JobStep {
                id: "launch".to_string(),
                label: "Launching Ampere A1 instance".to_string(),
            },
            JobStep {
                id: "wireguard_ready".to_string(),
                label: "Waiting for WireGuard to start".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn does_not_offer_spot_servers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let supports_spot = provider.supports_spot();

    // Then
    assert!(!supports_spot);
    Ok(())
}

#[tokio::test]
async fn is_the_oracle_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let name = provider.get_provider_name();

    // Then
    assert_eq!(name, CloudProviderName::Oracle);
    Ok(())
}

#[tokio::test]
async fn checks_no_permission() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(permissions, []);
    Ok(())
}
