use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, CloudProviderName},
    jobs::JobStep,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn provisions_an_account_in_no_step() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let steps = provider.get_provision_account_steps();

    // Then
    assert_eq!(steps, []);
    Ok(())
}

#[tokio::test]
async fn enables_a_region_in_four_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let steps = provider.get_enable_region_steps("eu-west-3");

    // Then
    assert_eq!(
        steps,
        [
            JobStep {
                id: "setup_vpc".to_string(),
                label: "Creating VPC".to_string(),
            },
            JobStep {
                id: "setup_igw".to_string(),
                label: "Creating internet gateway".to_string(),
            },
            JobStep {
                id: "region_subnets".to_string(),
                label: "Creating subnets".to_string(),
            },
            JobStep {
                id: "region_security_group".to_string(),
                label: "Configuring security group".to_string(),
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
    let steps = provider.get_spawn_steps("eu-west-3");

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
                label: "Launching EC2 instance".to_string(),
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
async fn offers_spot_servers() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let supports_spot = provider.supports_spot();

    // Then
    assert!(supports_spot);
    Ok(())
}

#[tokio::test]
async fn is_the_aws_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider(&server);

    // When
    let name = provider.get_provider_name();

    // Then
    assert_eq!(name, CloudProviderName::Aws);
    Ok(())
}
