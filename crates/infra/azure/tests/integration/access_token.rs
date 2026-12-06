use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{cloud_provider::CloudProvider, error::ErrorKind};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{
    build_provider, build_provider_with_refused_access_token,
    script_existing_network_security_group, script_existing_subnet,
    script_existing_virtual_network,
};

#[tokio::test]
async fn fails_with_the_reason_when_the_access_token_is_refused() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider_with_refused_access_token(&server)?;

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "the client secret has expired");
    Ok(())
}

#[tokio::test]
async fn calls_the_cloud_for_nothing_when_the_access_token_is_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider_with_refused_access_token(&server)?;

    // When
    drop(provider.get_regions().await);

    // Then
    assert_eq!(server.requests_received(), []);
    Ok(())
}

#[tokio::test]
async fn keeps_the_kind_of_the_failure_when_the_access_token_is_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let provider = build_provider_with_refused_access_token(&server)?;

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authentication));
    Ok(())
}

#[tokio::test]
async fn sends_the_access_token_as_a_bearer_token() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/locations?api-version=2022-12-01",
        200,
        r#"{"value":[]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    provider.get_regions().await?;

    // Then
    assert_eq!(
        server.header_values_received("authorization"),
        ["Bearer test-access-token"]
    );
    Ok(())
}

#[tokio::test]
async fn sends_the_access_token_with_every_request_of_an_operation()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_existing_network_security_group(&server);
    script_existing_virtual_network(&server);
    script_existing_subnet(&server);
    let provider = build_provider(&server)?;

    // When
    provider
        .run_enable_region_step("region_vnet", "westeurope")
        .await?;

    // Then
    assert_eq!(
        server.header_values_received("authorization"),
        [
            "Bearer test-access-token",
            "Bearer test-access-token",
            "Bearer test-access-token",
        ]
    );
    Ok(())
}
