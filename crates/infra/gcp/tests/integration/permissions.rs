use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::{ReceivedRequest, ScriptedHttpServer};
use pretty_assertions::assert_eq;

use crate::support::{connect_provider, script_enabled_api};

#[tokio::test]
async fn asks_the_cloud_about_every_permission_the_app_needs() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "cloudresourcemanager.googleapis.com");
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        200,
        "{}",
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.verify_permissions().await?;

    // Then
    assert_eq!(
        server.requests_received_with_method("POST"),
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/cloudresourcemanager/v1/projects/example-project:testIamPermissions".to_string(),
            body: r#"{"permissions":["compute.disks.create","compute.disks.delete","compute.firewalls.create","compute.firewalls.delete","compute.firewalls.get","compute.firewalls.update","compute.globalOperations.get","compute.images.get","compute.instances.create","compute.instances.delete","compute.instances.get","compute.instances.list","compute.instances.setLabels","compute.instances.setMetadata","compute.instances.setTags","compute.networks.create","compute.networks.delete","compute.networks.get","compute.networks.updatePolicy","compute.regionOperations.get","compute.regions.list","compute.subnetworks.create","compute.subnetworks.delete","compute.subnetworks.get","compute.subnetworks.list","compute.subnetworks.update","compute.subnetworks.use","compute.subnetworks.useExternalIp","compute.zoneOperations.get","serviceusage.operations.get","serviceusage.services.enable","serviceusage.services.get"]}"#.to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn reports_as_granted_the_permissions_the_cloud_returns() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "cloudresourcemanager.googleapis.com");
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        200,
        r#"{"permissions":["compute.instances.create","compute.instances.delete"]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        ["compute.instances.create", "compute.instances.delete"]
    );
    Ok(())
}

#[tokio::test]
async fn reports_as_denied_the_permissions_the_cloud_leaves_out() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "cloudresourcemanager.googleapis.com");
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        200,
        r#"{"permissions":["compute.firewalls.create","compute.firewalls.delete","compute.firewalls.get","compute.firewalls.update","compute.globalOperations.get","compute.images.get","compute.instances.create","compute.instances.delete","compute.instances.get","compute.instances.list","compute.instances.setLabels","compute.instances.setMetadata","compute.instances.setTags","compute.networks.create","compute.networks.delete","compute.networks.get","compute.networks.updatePolicy","compute.regionOperations.get","compute.regions.list","compute.subnetworks.create","compute.subnetworks.delete","compute.subnetworks.get","compute.subnetworks.list","compute.subnetworks.update","compute.subnetworks.use","compute.subnetworks.useExternalIp","compute.zoneOperations.get","serviceusage.operations.get","serviceusage.services.enable","serviceusage.services.get"]}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        ["compute.disks.create", "compute.disks.delete"]
    );
    Ok(())
}

#[tokio::test]
async fn reports_every_permission_as_denied_when_the_cloud_returns_none()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "cloudresourcemanager.googleapis.com");
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        200,
        "{}",
    );
    let provider = connect_provider(&server).await?;

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions.iter().filter(|status| status.granted).count(),
        0
    );
    Ok(())
}

#[tokio::test]
async fn enables_the_resource_manager_api_when_it_is_disabled() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /serviceusage/v1/projects/example-project/services/cloudresourcemanager.googleapis.com",
        200,
        r#"{"state":"DISABLED"}"#,
    );
    server.respond(
        "POST /serviceusage/v1/projects/example-project/services/cloudresourcemanager.googleapis.com:enable",
        200,
        r#"{"name":"operations/enable-1"}"#,
    );
    server.respond(
        "GET /serviceusage/v1/operations/enable-1",
        200,
        r#"{"done":true}"#,
    );
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        200,
        "{}",
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.verify_permissions().await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("POST")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/serviceusage/v1/projects/example-project/services/cloudresourcemanager.googleapis.com:enable",
            "/cloudresourcemanager/v1/projects/example-project:testIamPermissions"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn reports_the_message_of_the_cloud_when_the_check_is_rejected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    script_enabled_api(&server, "cloudresourcemanager.googleapis.com");
    server.respond(
        "POST /cloudresourcemanager/v1/projects/example-project:testIamPermissions",
        403,
        r#"{"error":{"code":403,"message":"The caller does not have permission","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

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
        "POST http://cloud/cloudresourcemanager/v1/projects/example-project:testIamPermissions rejected with HTTP 403: The caller does not have permission"
    );
    Ok(())
}
