use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CloudProvider, TerminateInstanceParams},
    error::ErrorKind,
};
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;

use crate::support::build_provider;

#[tokio::test]
async fn asks_the_region_to_terminate_the_server() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        200,
        "<TerminateInstancesResponse><instancesSet/></TerminateInstancesResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-west-3",
            instance_id: "i-0123456789abcdef0",
        })
        .await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/ec2.eu-west-3/".to_string(),
            body: "Action=TerminateInstances&Version=2016-11-15&InstanceId.1=i-0123456789abcdef0"
                .to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_server_does_not_exist()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        400,
        "<Response><Errors><Error><Code>InvalidInstanceID.NotFound</Code><Message>The instance ID 'i-0123456789abcdef0' does not exist</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-west-3",
            instance_id: "i-0123456789abcdef0",
        })
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "ec2:TerminateInstances rejected with InvalidInstanceID.NotFound: The instance ID 'i-0123456789abcdef0' does not exist"
    );
    Ok(())
}

#[tokio::test]
async fn classifies_the_failure_as_not_found_when_the_server_does_not_exist()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains(
        "POST /ec2.eu-west-3/",
        "Action=TerminateInstances&",
        400,
        "<Response><Errors><Error><Code>InvalidInstanceID.NotFound</Code><Message>The instance ID 'i-0123456789abcdef0' does not exist</Message></Error></Errors><RequestID>request-1</RequestID></Response>",
    );
    let provider = build_provider(&server);

    // When
    let kind = provider
        .terminate_instance(&TerminateInstanceParams {
            region: "eu-west-3",
            instance_id: "i-0123456789abcdef0",
        })
        .await
        .err()
        .map(|error| error.kind());

    // Then
    assert_eq!(kind, Some(ErrorKind::NotFound));
    Ok(())
}
