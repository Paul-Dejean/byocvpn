use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
async fn sends_the_keys_and_addresses_of_the_saved_config_when_disconnected()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;
    create_dir_all(directory.path().join("configs"))?;
    write(
        directory
            .path()
            .join("configs/aws-eu-west-3-i-0123456789abcdef0.conf"),
        CLIENT_CONFIG,
    )?;

    // When
    connect(&context, build_connect_target()).await?;

    // Then
    assert_eq!(
        daemon.commands_received().last(),
        Some(&DaemonCommand::Connect(Box::new(VpnConnectParams {
            instance_id: "i-0123456789abcdef0".to_string(),
            private_key: vec![0x11; 32],
            public_key: vec![0x22; 32],
            server_endpoint: "203.0.113.10:51820".parse()?,
            private_ipv4: "10.66.66.2/24".parse()?,
            private_ipv6: "fd86:ea04:1111::2/128".parse()?,
            dns_servers: vec!["10.66.66.1".to_string()],
            region: "eu-west-3".to_string(),
            provider: CloudProviderName::Aws,
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: None,
        })))
    );
    Ok(())
}

#[tokio::test]
async fn rejects_when_already_connected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new().connected_to(build_connected_instance());
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let message = connect(&context, build_connect_target())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "already connected to i-0123456789abcdef0; disconnect first"
    );
    Ok(())
}

#[tokio::test]
async fn sends_no_connect_command_when_already_connected() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new().connected_to(build_connected_instance());
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    drop(connect(&context, build_connect_target()).await);

    // Then
    assert_eq!(daemon.commands_received(), [DaemonCommand::Status]);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_server_has_no_saved_config() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new();
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let message = connect(&context, build_connect_target())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "failed to read the WireGuard config file");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_daemon_rejects_the_connect() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let provider = TestProvider::new(CloudProviderName::Aws);
    let daemon = TestDaemonClient::new().rejecting_commands("route addition failed");
    let context = AppContext::open_in(
        directory.path().to_path_buf(),
        Arc::new(TestProviderFactory::new().with_provider(&provider)),
        Arc::new(daemon.clone()),
        Arc::new(TestReadinessProbe::new()),
    )?;

    // When
    let message = connect(&context, build_connect_target())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "route addition failed");
    Ok(())
}
