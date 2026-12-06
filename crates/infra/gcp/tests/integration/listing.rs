use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::{
    CapacityMode, CloudProvider, CloudProviderName, InstanceInfo, InstanceState,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{connect_provider, respond_to_compute};

#[tokio::test]
async fn lists_the_server_with_its_zone_and_public_addresses() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"RUNNING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "europe-west9-a/byocvpn-0123456789ab".to_string(),
            name: Some("byocvpn-0123456789ab".to_string()),
            region: "europe-west9".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: "203.0.113.10".to_string(),
            public_ip_v6: "2600:1900:4000:a100::10".to_string(),
            provider: CloudProviderName::Gcp,
            instance_type: "e2-micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn lists_only_the_servers_of_the_region_when_a_region_is_given()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"RUNNING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]},"zones/us-east1-b":{"instances":[{"name":"byocvpn-ffffffffffff","status":"RUNNING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/us-east1-b/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(Some("us-east1")).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["us-east1-b/byocvpn-ffffffffffff"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_nothing_when_a_zone_holds_no_server() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"warning":{"code":"NO_RESULTS_ON_PAGE"}}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(instances, []);
    Ok(())
}

#[tokio::test]
async fn asks_the_cloud_only_for_the_servers_labelled_by_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    provider.list_instances(None).await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_method("GET")
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        [
            "/compute/v1/projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500&%24alt=json&%24apiVersion=2026-09-01"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spot_when_it_uses_the_spot_provisioning_model()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"RUNNING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"SPOT"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.capacity_mode)
            .collect::<Vec<CapacityMode>>(),
        [CapacityMode::Spot]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_stopping()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"STOPPING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_suspending()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"SUSPENDING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopped_when_the_cloud_reports_it_suspended()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"SUSPENDED","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopped_when_the_cloud_reports_it_stopped()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"STOPPED","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_error_when_the_cloud_reports_it_repairing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"REPAIRING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Error]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_provisioning()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"PROVISIONING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_staging()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"STAGING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopped_when_the_cloud_reports_it_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"TERMINATED","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_without_addresses_when_it_has_no_network_interface()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"RUNNING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances,
        [InstanceInfo {
            id: "europe-west9-a/byocvpn-0123456789ab".to_string(),
            name: Some("byocvpn-0123456789ab".to_string()),
            region: "europe-west9".to_string(),
            state: InstanceState::Running,
            error_reason: None,
            public_ip_v4: String::new(),
            public_ip_v6: String::new(),
            provider: CloudProviderName::Gcp,
            instance_type: "e2-micro".to_string(),
            launched_at: Some("2026-01-01T00:00:00Z".parse()?),
            spawn_id: Some("spawn-1".to_string()),
            capacity_mode: CapacityMode::OnDemand,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn names_the_failed_operation_when_the_cloud_rejects_the_listing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        403,
        r#"{"error":{"code":403,"message":"Required permission is missing","status":"PERMISSION_DENIED"}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let message = provider
        .list_instances(None)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string())
        .replace(&server.get_url(), "http://cloud");

    // Then
    assert_eq!(message, "compute.instances.list failed");
    Ok(())
}

#[tokio::test]
async fn lists_the_server_as_spawning_when_the_cloud_reports_it_pending()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"PENDING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_deprovisioning()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"DEPROVISIONING","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_as_stopping_when_the_cloud_reports_it_pending_stop()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"PENDING_STOP","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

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
async fn lists_the_server_in_an_unknown_state_when_the_cloud_reports_a_status_it_does_not_know()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    respond_to_compute(
        &server,
        "GET",
        "projects/example-project/aggregated/instances?filter=labels.created-by%3Dbyocvpn&maxResults=500",
        200,
        r#"{"items":{"zones/europe-west9-a":{"instances":[{"name":"byocvpn-0123456789ab","status":"SOMETHING_NEW","machineType":"https://www.googleapis.com/compute/v1/projects/example-project/zones/europe-west9-a/machineTypes/e2-micro","creationTimestamp":"2026-01-01T00:00:00.000+00:00","labels":{"created-by":"byocvpn","byocvpn-spawn-id":"spawn-1"},"networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.10"}],"ipv6AccessConfigs":[{"externalIpv6":"2600:1900:4000:a100::10"}]}],"scheduling":{"provisioningModel":"STANDARD"}}]}}}"#,
    );
    let provider = connect_provider(&server).await?;

    // When
    let instances = provider.list_instances(None).await?;

    // Then
    assert_eq!(
        instances
            .iter()
            .map(|instance| instance.state)
            .collect::<Vec<InstanceState>>(),
        [InstanceState::Unknown]
    );
    Ok(())
}
