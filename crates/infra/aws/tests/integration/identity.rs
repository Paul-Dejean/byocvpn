use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_aws::{AwsEndpoints, resolve_account_id_with_endpoints};
use byocvpn_core::error::ErrorKind;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_credentials;

#[tokio::test]
async fn returns_the_account_of_the_credentials() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );

    // When
    let account_id = resolve_account_id_with_endpoints(
        &build_credentials(),
        &AwsEndpoints::rooted_at(&server.get_url()),
    )
    .await?;

    // Then
    assert_eq!(account_id, "123456789012");
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_credentials_are_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>InvalidClientTokenId</Code><Message>The security token included in the request is invalid.</Message></Error><RequestId>request-1</RequestId></ErrorResponse>",
    );

    // When
    let message = resolve_account_id_with_endpoints(
        &build_credentials(),
        &AwsEndpoints::rooted_at(&server.get_url()),
    )
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "sts:GetCallerIdentity rejected with InvalidClientTokenId: The security token included in the request is invalid."
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_an_authentication_problem_when_the_credentials_are_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>InvalidClientTokenId</Code><Message>The security token included in the request is invalid.</Message></Error><RequestId>request-1</RequestId></ErrorResponse>",
    );

    // When
    let kind = resolve_account_id_with_endpoints(
        &build_credentials(),
        &AwsEndpoints::rooted_at(&server.get_url()),
    )
    .await
    .err()
    .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authentication));
    Ok(())
}

#[tokio::test]
async fn fails_when_the_identity_has_no_account() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );

    // When
    let message = resolve_account_id_with_endpoints(
        &build_credentials(),
        &AwsEndpoints::rooted_at(&server.get_url()),
    )
    .await
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "caller identity is missing account");
    Ok(())
}
