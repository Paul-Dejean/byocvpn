use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::{
    cloud_provider::{CapacityMode, CloudProviderName, InstanceInfo},
    instances::{list_instances, terminate_instance},
    jobs::spawn::run_spawn_job,
    test_support::{
        ProviderOperation, RecordingObserver, TestDaemonClient, TestProvider, TestProviderFactory,
        TestReadinessProbe, build_instance,
    },
};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::open_context;

#[tokio::test]
async fn lists_the_servers_of_both_clouds_when_one_was_spawned_on_each()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let aws = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&["launch"]);
    let gcp = TestProvider::new(CloudProviderName::Gcp)
        .with_spawn_steps(&["launch"])
        .launching(InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            public_ip_v4: "203.0.113.20".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new()
            .with_provider(&aws)
            .with_provider(&gcp),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    run_spawn_job(
        &aws,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_spawn_job(
        &gcp,
        &context,
        "europe-west9",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing
            .instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0", "gcp-instance-1"]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_the_server_of_the_other_cloud_when_one_server_is_terminated()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let aws = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&["launch"]);
    let gcp = TestProvider::new(CloudProviderName::Gcp)
        .with_spawn_steps(&["launch"])
        .launching(InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            public_ip_v4: "203.0.113.20".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new()
            .with_provider(&aws)
            .with_provider(&gcp),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    run_spawn_job(
        &aws,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_spawn_job(
        &gcp,
        &context,
        "europe-west9",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;

    // When
    terminate_instance(
        &context,
        CloudProviderName::Aws,
        "eu-west-3",
        "i-0123456789abcdef0",
    )
    .await?;

    // Then
    assert_eq!(
        gcp.instances()
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["gcp-instance-1"]
    );
    Ok(())
}

#[tokio::test]
async fn lists_the_servers_of_the_working_cloud_when_the_other_cloud_is_down()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let aws = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&["launch"]);
    let gcp = TestProvider::new(CloudProviderName::Gcp)
        .with_spawn_steps(&["launch"])
        .launching(InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            public_ip_v4: "203.0.113.20".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new()
            .with_provider(&aws)
            .with_provider(&gcp),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    run_spawn_job(
        &aws,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_spawn_job(
        &gcp,
        &context,
        "europe-west9",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    gcp.start_failing(ProviderOperation::ListInstances, "service unavailable");

    // When
    let listing = list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        listing
            .instances
            .iter()
            .map(|instance| instance.id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn keeps_tracking_the_server_of_a_cloud_that_is_down_when_listing()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let aws = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&["launch"]);
    let gcp = TestProvider::new(CloudProviderName::Gcp)
        .with_spawn_steps(&["launch"])
        .launching(InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            public_ip_v4: "203.0.113.20".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new()
            .with_provider(&aws)
            .with_provider(&gcp),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    run_spawn_job(
        &aws,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_spawn_job(
        &gcp,
        &context,
        "europe-west9",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    gcp.start_failing(ProviderOperation::ListInstances, "service unavailable");

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context
            .ledger
            .list_running_entries()
            .iter()
            .map(|entry| entry.instance_id.as_str())
            .collect::<Vec<&str>>(),
        ["gcp-instance-1", "i-0123456789abcdef0"]
    );
    Ok(())
}

#[tokio::test]
async fn stops_tracking_a_server_that_was_removed_at_the_cloud_outside_the_app()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let aws = TestProvider::new(CloudProviderName::Aws).with_spawn_steps(&["launch"]);
    let gcp = TestProvider::new(CloudProviderName::Gcp)
        .with_spawn_steps(&["launch"])
        .launching(InstanceInfo {
            id: "gcp-instance-1".to_string(),
            provider: CloudProviderName::Gcp,
            public_ip_v4: "203.0.113.20".to_string(),
            ..build_instance()
        });
    let daemon = TestDaemonClient::new();
    let context = open_context(
        directory.path(),
        TestProviderFactory::new()
            .with_provider(&aws)
            .with_provider(&gcp),
        &daemon,
        TestReadinessProbe::new(),
    )?;
    let observer = RecordingObserver::new();
    run_spawn_job(
        &aws,
        &context,
        "eu-west-3",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    run_spawn_job(
        &gcp,
        &context,
        "europe-west9",
        CapacityMode::OnDemand,
        &observer,
    )
    .await?;
    terminate_instance(
        &open_context(
            tempdir()?.path(),
            TestProviderFactory::new().with_provider(&gcp),
            &TestDaemonClient::new(),
            TestReadinessProbe::new(),
        )?,
        CloudProviderName::Gcp,
        "europe-west9",
        "gcp-instance-1",
    )
    .await?;

    // When
    list_instances(&context, None, None).await?;

    // Then
    assert_eq!(
        context
            .ledger
            .list_running_entries()
            .iter()
            .map(|entry| entry.instance_id.as_str())
            .collect::<Vec<&str>>(),
        ["i-0123456789abcdef0"]
    );
    Ok(())
}
