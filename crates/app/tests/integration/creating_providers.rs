use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use byocvpn_app::{CloudEndpoints, StoredCredentialsProviderFactory};
use byocvpn_core::{
    cloud_provider::CloudProviderName, managed_resources::ResourceNamespace,
    provider_factory::ProviderFactory,
};
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use crate::support::{
    build_aws_credentials, build_azure_credentials, build_gcp_credentials,
    build_oracle_credentials, script_aws_account,
};

#[tokio::test]
async fn creates_the_aws_provider_when_aws_credentials_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    script_aws_account(&server);
    build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let provider = factory.create(CloudProviderName::Aws).await?;

    // Then
    assert_eq!(provider.get_provider_name(), CloudProviderName::Aws);
    Ok(())
}

#[tokio::test]
async fn creates_the_azure_provider_when_azure_credentials_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_azure_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let provider = factory.create(CloudProviderName::Azure).await?;

    // Then
    assert_eq!(provider.get_provider_name(), CloudProviderName::Azure);
    Ok(())
}

#[tokio::test]
async fn creates_the_gcp_provider_when_gcp_credentials_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_gcp_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let provider = factory.create(CloudProviderName::Gcp).await?;

    // Then
    assert_eq!(provider.get_provider_name(), CloudProviderName::Gcp);
    Ok(())
}

#[tokio::test]
async fn creates_the_oracle_provider_when_oracle_credentials_were_saved()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let provider = factory.create(CloudProviderName::Oracle).await?;

    // Then
    assert_eq!(provider.get_provider_name(), CloudProviderName::Oracle);
    Ok(())
}

#[tokio::test]
async fn fails_naming_the_missing_field_when_the_provider_has_no_credentials()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let message = factory
        .create(CloudProviderName::Aws)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "missing required credential: access_key_id");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_saved_gcp_service_account_cannot_be_parsed()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    write(
        directory.path().join("credentials"),
        "[GCP]\nproject_id=byocvpn-project\nservice_account_json=not json\n",
    )?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());

    // When
    let message = factory
        .create(CloudProviderName::Gcp)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "service-account JSON is invalid");
    Ok(())
}

#[tokio::test]
async fn uses_the_credentials_saved_after_the_factory_was_built() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let directory = tempdir()?;
    let factory = StoredCredentialsProviderFactory::new(directory.path().to_path_buf());
    build_oracle_credentials()
        .save(directory.path(), &CloudEndpoints::default())
        .await?;

    // When
    let provider = factory.create(CloudProviderName::Oracle).await?;

    // Then
    assert_eq!(provider.get_provider_name(), CloudProviderName::Oracle);
    Ok(())
}

#[tokio::test]
async fn sends_the_calls_of_the_created_provider_to_the_given_endpoints()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    script_aws_account(&server);
    build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await?;
    server.respond(
        "POST /ec2.eu-west-3/",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );
    let factory = StoredCredentialsProviderFactory::with_endpoints(
        directory.path().to_path_buf(),
        CloudEndpoints::rooted_at(&server.get_url()),
    );
    let provider = factory.create(CloudProviderName::Aws).await?;

    // When
    provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        server
            .requests_received()
            .iter()
            .map(|request| request.path.as_str())
            .collect::<Vec<&str>>(),
        ["/sts.us-east-1/", "/ec2.eu-west-3/"]
    );
    Ok(())
}

#[tokio::test]
async fn sends_the_namespace_of_the_factory_to_the_cloud_with_the_created_provider()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let server = ScriptedHttpServer::start().await?;
    script_aws_account(&server);
    build_aws_credentials()
        .save(
            directory.path(),
            &CloudEndpoints::rooted_at(&server.get_url()),
        )
        .await?;
    server.respond(
        "POST /ec2.eu-west-3/",
        200,
        "<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>",
    );
    let factory = StoredCredentialsProviderFactory::with_endpoints(
        directory.path().to_path_buf(),
        CloudEndpoints::rooted_at(&server.get_url()),
    )
    .in_namespace(ResourceNamespace::new("byocvpn-e2e")?);
    let provider = factory.create(CloudProviderName::Aws).await?;

    // When
    provider.list_instances(Some("eu-west-3")).await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=DescribeInstances&")
            .iter()
            .map(|request| request.body.as_str())
            .collect::<Vec<&str>>(),
        [
            "Action=DescribeInstances&Version=2016-11-15&Filter.1.Name=tag%3Acreated-by&Filter.1.Value.1=byocvpn-e2e"
        ]
    );
    Ok(())
}
