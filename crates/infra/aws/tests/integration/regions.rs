use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, Region},
    error::ErrorKind,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn lists_each_region_with_its_continent() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>eu-west-3</regionName></item><item><regionName>ap-northeast-1</regionName></item><item><regionName>us-east-1</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    let provider = build_provider(&server);

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [
            Region {
                name: "eu-west-3".to_string(),
                country: "Europe".to_string(),
            },
            Region {
                name: "ap-northeast-1".to_string(),
                country: "Asia Pacific".to_string(),
            },
            Region {
                name: "us-east-1".to_string(),
                country: "North America".to_string(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn places_a_region_in_an_unknown_continent_when_its_prefix_is_not_recognised()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "<DescribeRegionsResponse><regionInfo><item><regionName>zz-newplace-1</regionName></item></regionInfo></DescribeRegionsResponse>",
    );
    let provider = build_provider(&server);

    // When
    let regions = provider.get_regions().await?;

    // Then
    assert_eq!(
        regions,
        [Region {
            name: "zz-newplace-1".to_string(),
            country: "Unknown".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_operation_code_and_message_when_listing_regions_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        403,
        "<Response><Errors><Error><Code>UnauthorizedOperation</Code><Message>You are not authorized to perform this operation.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:DescribeRegions rejected with UnauthorizedOperation: You are not authorized to perform this operation."
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_an_authorization_problem_when_the_operation_is_not_permitted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        403,
        "<Response><Errors><Error><Code>UnauthorizedOperation</Code><Message>You are not authorized to perform this operation.</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authorization));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_an_authentication_problem_when_the_credentials_are_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        401,
        "<Response><Errors><Error><Code>AuthFailure</Code><Message>AWS was not able to validate the provided access credentials</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authentication));
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_when_the_error_code_is_not_a_known_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        429,
        "<Response><Errors><Error><Code>SomethingNew</Code><Message>Slow down</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Quota));
    Ok(())
}

#[tokio::test]
async fn reports_the_operation_and_the_http_status_when_a_rejection_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        400,
        "the gateway is confused",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:DescribeRegions returned an answer that could not be read (HTTP 400)"
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_operation_and_the_http_status_when_a_successful_answer_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        200,
        "the gateway is confused",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:DescribeRegions returned an answer that could not be read (HTTP 200)"
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_internals_of_the_sdk_out_of_the_error_detail_when_the_rejection_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        400,
        "the gateway is confused",
    );
    let provider = build_provider(&server);

    // When
    let description = provider
        .get_regions()
        .await
        .err()
        .map_or_else(String::new, |error| error.describe());

    // Then
    assert_eq!(
        description,
        "ec2:DescribeRegions returned an answer that could not be read (HTTP 400)"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_by_the_http_status_when_the_rejection_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.us-east-1/",
        "Action=DescribeRegions&",
        403,
        "the gateway is confused",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider.get_regions().await.err().map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::Authorization));
    Ok(())
}
