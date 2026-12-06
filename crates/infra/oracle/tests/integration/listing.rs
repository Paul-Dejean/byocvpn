use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{
    CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{build_provider, script_server_addresses};

#[tokio::test]
async fn lists_the_server_with_its_public_addresses_when_a_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "ocid1.instance.oc1..server".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-paris-1".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2603:c020:4000:a100::10".to_string(),
            provider: CloudProviderName::Oracle,
            instance_type: "VM.Standard.A1.Flex".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn leaves_out_a_server_the_app_did_not_create() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"someone-elses-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"team":"billing"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn lists_a_server_tagged_by_the_app_when_it_was_renamed() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"renamed","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_a_server_named_by_the_app_when_it_has_no_tags() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex"}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_stopped_when_the_cloud_reports_it_stopped()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"STOPPED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Stopped]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_stopping()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"STOPPING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Stopping]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_provisioning()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"PROVISIONING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Spawning]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_starting()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"STARTING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Spawning]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminating_when_the_cloud_reports_it_terminating()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminating]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_terminated_when_the_cloud_reports_it_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Terminated]
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_no_address_when_the_server_is_terminated() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"TERMINATED","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_without_addresses_when_its_network_interface_cannot_be_read()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(Some("eu-paris-1")).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "ocid1.instance.oc1..server".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-paris-1".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: String::new(),
            public_ip_v6: String::new(),
            provider: CloudProviderName::Oracle,
            instance_type: "VM.Standard.A1.Flex".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_servers_of_every_subscribed_region_when_no_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-frankfurt-1","status":"READY"},{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    server.respond(
        "GET /iaas.eu-frankfurt-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        "[]",
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "ocid1.instance.oc1..server".to_string(),
            name: Some("byocvpn-server".to_string()),
            region: "eu-paris-1".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2603:c020:4000:a100::10".to_string(),
            provider: CloudProviderName::Oracle,
            instance_type: "VM.Standard.A1.Flex".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_servers_of_the_other_regions_when_one_region_cannot_be_listed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /identity.eu-frankfurt-1/20160918/tenancies/ocid1.tenancy.oc1..example/regionSubscriptions",
        200,
        r#"[{"regionName":"eu-frankfurt-1","status":"READY"},{"regionName":"eu-paris-1","status":"READY"}]"#,
    );
    server.respond(
        "GET /iaas.eu-frankfurt-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        500,
        r#"{"code":"InternalServerError","message":"Out of service"}"#,
    );
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        200,
        r#"[{"id":"ocid1.instance.oc1..server","displayName":"byocvpn-server","lifecycleState":"RUNNING","shape":"VM.Standard.A1.Flex","timeCreated":"2026-01-01T00:00:00Z","freeformTags":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"}}]"#,
    );
    script_server_addresses(&server, "eu-paris-1");
    let provider = build_provider(&server);

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["ocid1.instance.oc1..server"]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_given_region_cannot_be_listed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "GET /iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example",
        500,
        r#"{"code":"InternalServerError","message":"Out of service"}"#,
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .list_instances(Some("eu-paris-1"))
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(
        message,
        "GET http://cloud/iaas.eu-paris-1/20160918/instances?compartmentId=ocid1.tenancy.oc1..example rejected with HTTP 500: Out of service"
    );
    Ok(())
}
