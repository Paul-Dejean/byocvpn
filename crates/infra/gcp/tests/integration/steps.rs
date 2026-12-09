use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, CloudProviderName},
    jobs::JobStep,
};
use byocvpn_gcp::{GcpCredentials, GcpProvider};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::connect_provider;

#[tokio::test]
async fn provisions_an_account_in_three_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let steps = provider.get_provision_account_steps();

    // Then
    assert_eq!(
        steps,
        [
            JobStep {
                id: "setup_api".to_string(),
                label: "Enabling Compute Engine API".to_string(),
            },
            JobStep {
                id: "setup_vpc".to_string(),
                label: "Creating VPC network".to_string(),
            },
            JobStep {
                id: "setup_firewall".to_string(),
                label: "Creating firewall rules".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn enables_a_region_in_one_step() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let steps = provider.get_enable_region_steps("europe-west9");

    // Then
    assert_eq!(
        steps,
        [JobStep {
            id: "region_subnet".to_string(),
            label: "Creating regional subnet".to_string(),
        },]
    );
    Ok(())
}

#[tokio::test]
async fn spawns_a_server_in_three_steps() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let steps = provider.get_spawn_steps("europe-west9");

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
                label: "Launching Compute Engine instance".to_string(),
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
    let provider = connect_provider(&server).await?;

    // When
    let supports_spot = provider.supports_spot();

    // Then
    assert!(supports_spot);
    Ok(())
}

#[tokio::test]
async fn is_the_gcp_provider() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = connect_provider(&server).await?;

    // When
    let name = provider.get_provider_name();

    // Then
    assert_eq!(name, CloudProviderName::Gcp);
    Ok(())
}

#[tokio::test]
async fn fails_to_connect_when_the_service_account_is_not_json() {
    // When
    let message = GcpProvider::connect(GcpCredentials {
        project_id: "example-project".to_string(),
        service_account_json: "not json".to_string(),
    })
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "service-account JSON is invalid");
}

#[tokio::test]
async fn fails_to_connect_when_the_service_account_names_no_project() {
    // When
    let message = GcpProvider::connect(GcpCredentials {
        project_id: "example-project".to_string(),
        service_account_json: r#"{"type":"service_account"}"#.to_string(),
    })
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "service-account JSON is missing project_id");
}

#[tokio::test]
async fn fails_to_connect_when_the_service_account_holds_no_key() {
    // When
    let message = GcpProvider::connect(GcpCredentials {
        project_id: "example-project".to_string(),
        service_account_json: r#"{"type":"service_account","project_id":"example-project"}"#
            .to_string(),
    })
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "service-account credentials are invalid");
}
