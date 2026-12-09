use pretty_assertions::assert_eq;

use super::*;

#[tokio::test]
#[ignore = "builds images and starts privileged Docker containers"]
async fn reports_ready_when_the_script_has_run() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ServerContainer::start(ServerImage::AmazonLinux2023).await?;
    let startup_script = generate_server_startup_script(
        PackageManager::Dnf,
        "ERERERERERERERERERERERERERERERERERERERERERE=",
        "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
    )?;

    // When
    server.run_until_setup_ends(&startup_script).await?;

    // Then
    assert_eq!(server.read_status().await?, r#"{"status":"ready"}"#);
    Ok(())
}

#[tokio::test]
#[ignore = "builds images and starts privileged Docker containers"]
async fn has_the_client_as_its_only_wireguard_peer_when_the_script_has_run()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ServerContainer::start(ServerImage::AmazonLinux2023).await?;
    let startup_script = generate_server_startup_script(
        PackageManager::Dnf,
        "ERERERERERERERERERERERERERERERERERERERERERE=",
        "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
    )?;

    // When
    server.run_until_setup_ends(&startup_script).await?;

    // Then
    assert_eq!(
        server.read_wireguard_peers()?,
        ["IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI="]
    );
    Ok(())
}

#[tokio::test]
#[ignore = "builds images and starts privileged Docker containers"]
async fn listens_on_the_wireguard_port_when_the_script_has_run() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let server = ServerContainer::start(ServerImage::AmazonLinux2023).await?;
    let startup_script = generate_server_startup_script(
        PackageManager::Dnf,
        "ERERERERERERERERERERERERERERERERERERERERERE=",
        "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
    )?;

    // When
    server.run_until_setup_ends(&startup_script).await?;

    // Then
    assert_eq!(server.read_wireguard_listen_port()?, "51820");
    Ok(())
}
