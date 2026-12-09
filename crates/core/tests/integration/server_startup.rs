use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::instances::server_startup::{PackageManager, generate_server_startup_script};
use serde_json::{Value, from_str, json};

use crate::support::server_container::{ServerContainer, ServerImage};

mod ubuntu {
    use pretty_assertions::assert_eq;

    use super::*;

    #[tokio::test]
    #[ignore = "builds images and starts privileged Docker containers"]
    async fn reports_ready_when_the_script_has_run() -> StdResult<(), Box<dyn StdError>> {
        // Given
        let server = ServerContainer::start(ServerImage::Ubuntu2204).await?;
        let startup_script = generate_server_startup_script(
            PackageManager::Apt,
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
        let server = ServerContainer::start(ServerImage::Ubuntu2204).await?;
        let startup_script = generate_server_startup_script(
            PackageManager::Apt,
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
    async fn listens_on_the_wireguard_port_when_the_script_has_run()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let server = ServerContainer::start(ServerImage::Ubuntu2204).await?;
        let startup_script = generate_server_startup_script(
            PackageManager::Apt,
            "ERERERERERERERERERERERERERERERERERERERERERE=",
            "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
        )?;

        // When
        server.run_until_setup_ends(&startup_script).await?;

        // Then
        assert_eq!(server.read_wireguard_listen_port()?, "51820");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "builds images and starts privileged Docker containers"]
    async fn reports_an_error_when_the_packages_cannot_be_installed()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let server = ServerContainer::start(ServerImage::Ubuntu2204).await?;
        let startup_script_for_another_distribution = generate_server_startup_script(
            PackageManager::Dnf,
            "ERERERERERERERERERERERERERERERERERERERERERE=",
            "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
        )?;

        // When
        server
            .run_until_setup_ends(&startup_script_for_another_distribution)
            .await?;

        // Then
        let status: Value = from_str(&server.read_status().await?)?;
        assert_eq!(status.get("status"), Some(&json!("error")));
        Ok(())
    }

    #[tokio::test]
    #[ignore = "builds images and starts privileged Docker containers"]
    async fn gives_the_failed_command_as_the_reason_when_the_packages_cannot_be_installed()
    -> StdResult<(), Box<dyn StdError>> {
        // Given
        let server = ServerContainer::start(ServerImage::Ubuntu2204).await?;
        let startup_script_for_another_distribution = generate_server_startup_script(
            PackageManager::Dnf,
            "ERERERERERERERERERERERERERERERERERERERERERE=",
            "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=",
        )?;

        // When
        server
            .run_until_setup_ends(&startup_script_for_another_distribution)
            .await?;

        // Then
        let status = server.read_status().await?;
        assert!(
            status.contains("command failed: dnf install -y wireguard-tools iptables."),
            "{status}"
        );
        Ok(())
    }
}

mod amazon_linux {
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
    async fn listens_on_the_wireguard_port_when_the_script_has_run()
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
        assert_eq!(server.read_wireguard_listen_port()?, "51820");
        Ok(())
    }
}
