use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn returns_the_instance_when_a_provider_lists_it() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let instance = require_instance(&context, "i-0123456789abcdef0").await?;

    // Then
    assert_eq!(instance, build_instance());
    Ok(())
}

#[tokio::test]
async fn fails_when_no_provider_lists_the_instance() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws).with_instance(build_instance());
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let message = require_instance(&context, "i-missing")
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "instance i-missing was not found");
    Ok(())
}
