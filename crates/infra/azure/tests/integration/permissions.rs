use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn checks_every_action_the_app_needs() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["*"],"notActions":[]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        [
            "Microsoft.Compute/register/action",
            "Microsoft.Compute/locations/operations/read",
            "Microsoft.Compute/skus/read",
            "Microsoft.Compute/virtualMachines/read",
            "Microsoft.Compute/virtualMachines/write",
            "Microsoft.Compute/virtualMachines/delete",
            "Microsoft.Network/register/action",
            "Microsoft.Network/locations/operations/read",
            "Microsoft.Network/locations/operationResults/read",
            "Microsoft.Network/networkInterfaces/join/action",
            "Microsoft.Network/networkInterfaces/read",
            "Microsoft.Network/networkInterfaces/write",
            "Microsoft.Network/networkInterfaces/delete",
            "Microsoft.Network/networkSecurityGroups/join/action",
            "Microsoft.Network/networkSecurityGroups/read",
            "Microsoft.Network/networkSecurityGroups/write",
            "Microsoft.Network/networkSecurityGroups/delete",
            "Microsoft.Network/publicIPAddresses/join/action",
            "Microsoft.Network/publicIPAddresses/read",
            "Microsoft.Network/publicIPAddresses/write",
            "Microsoft.Network/publicIPAddresses/delete",
            "Microsoft.Network/virtualNetworks/read",
            "Microsoft.Network/virtualNetworks/write",
            "Microsoft.Network/virtualNetworks/delete",
            "Microsoft.Network/virtualNetworks/subnets/join/action",
            "Microsoft.Network/virtualNetworks/subnets/read",
            "Microsoft.Network/virtualNetworks/subnets/write",
            "Microsoft.Network/virtualNetworks/subnets/delete",
            "Microsoft.Resources/register/action",
            "Microsoft.Resources/subscriptions/locations/read",
            "Microsoft.Resources/subscriptions/providers/read",
            "Microsoft.Resources/subscriptions/resourceGroups/read",
            "Microsoft.Resources/subscriptions/resourceGroups/write",
            "Microsoft.Resources/subscriptions/resourceGroups/delete",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn grants_every_action_when_the_role_allows_everything() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["*"],"notActions":[]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn denies_an_action_the_role_excludes() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["*"],"notActions":["Microsoft.Compute/virtualMachines/delete"]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        ["Microsoft.Compute/virtualMachines/delete"]
    );
    Ok(())
}

#[tokio::test]
async fn denies_the_actions_outside_the_namespaces_the_role_allows()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["Microsoft.Compute/*","Microsoft.Network/*"]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        [
            "Microsoft.Resources/register/action",
            "Microsoft.Resources/subscriptions/locations/read",
            "Microsoft.Resources/subscriptions/providers/read",
            "Microsoft.Resources/subscriptions/resourceGroups/read",
            "Microsoft.Resources/subscriptions/resourceGroups/write",
            "Microsoft.Resources/subscriptions/resourceGroups/delete",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn grants_an_action_when_a_second_role_allows_what_the_first_excludes()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["*"],"notActions":["Microsoft.Compute/virtualMachines/delete"]},{"actions":["Microsoft.Compute/virtualMachines/*"]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn matches_the_actions_of_a_role_without_regard_to_case() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["microsoft.compute/*","MICROSOFT.NETWORK/*","Microsoft.Resources/*"]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn grants_only_the_read_actions_when_the_role_allows_reading()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[{"actions":["*/read"]}]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        [
            "Microsoft.Compute/locations/operations/read",
            "Microsoft.Compute/skus/read",
            "Microsoft.Compute/virtualMachines/read",
            "Microsoft.Network/locations/operations/read",
            "Microsoft.Network/locations/operationResults/read",
            "Microsoft.Network/networkInterfaces/read",
            "Microsoft.Network/networkSecurityGroups/read",
            "Microsoft.Network/publicIPAddresses/read",
            "Microsoft.Network/virtualNetworks/read",
            "Microsoft.Network/virtualNetworks/subnets/read",
            "Microsoft.Resources/subscriptions/locations/read",
            "Microsoft.Resources/subscriptions/providers/read",
            "Microsoft.Resources/subscriptions/resourceGroups/read",
        ]
    );
    Ok(())
}

#[tokio::test]
async fn denies_every_action_when_the_identity_has_no_role() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        200,
        r#"{"value":[]}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_permissions_cannot_be_read() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01",
        401,
        r#"{"error":{"code":"InvalidAuthenticationToken","message":"The access token is invalid."}}"#,
    );
    let provider = build_provider(&server)?;

    // When
    let message = provider
        .verify_permissions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/subscriptions/sub-1/providers/Microsoft.Authorization/permissions?api-version=2018-07-01 rejected with HTTP 401 InvalidAuthenticationToken: The access token is invalid."
    );
    Ok(())
}
