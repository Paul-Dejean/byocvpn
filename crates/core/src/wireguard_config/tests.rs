use std::{error::Error as StdError, fs::write, result::Result as StdResult};

use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;

const CLIENT_CONFIG: &str = "\
[Interface]
PrivateKey = ERERERERERERERERERERERERERERERERERERERERERE=
Address = 10.66.66.2/24, fd86:ea04:1111::2/128
DNS = 10.66.66.1

[Peer]
PublicKey = IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiI=
Endpoint = 203.0.113.10:51820
AllowedIPs = 0.0.0.0/0, ::/0
";

#[tokio::test]
async fn reads_the_keys_addresses_and_endpoint_when_the_config_is_complete()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory
        .path()
        .join("aws-eu-west-3-i-0123456789abcdef0.conf");
    write(&config_path, CLIENT_CONFIG)?;

    // When
    let config = parse_wireguard_config(&config_path.to_string_lossy()).await?;

    // Then
    assert_eq!(
        config,
        WireguardConfig {
            instance_id: "aws-eu-west-3-i-0123456789abcdef0".to_string(),
            private_key: vec![0x11; 32],
            public_key: vec![0x22; 32],
            server_endpoint: "203.0.113.10:51820".parse()?,
            private_ipv4: "10.66.66.2/24".parse()?,
            private_ipv6: "fd86:ea04:1111::2/128".parse()?,
            dns_servers: vec!["10.66.66.1".to_string()],
        }
    );
    Ok(())
}

#[tokio::test]
async fn reads_every_dns_server_when_they_are_separated_by_commas_and_spaces()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        CLIENT_CONFIG.replace(
            "DNS = 10.66.66.1",
            "DNS = 1.1.1.1,1.0.0.1  2606:4700:4700::1111",
        ),
    )?;

    // When
    let config = parse_wireguard_config(&config_path.to_string_lossy()).await?;

    // Then
    assert_eq!(
        config.dns_servers,
        ["1.1.1.1", "1.0.0.1", "2606:4700:4700::1111"]
    );
    Ok(())
}

#[tokio::test]
async fn has_no_dns_server_when_the_config_names_none() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        CLIENT_CONFIG.replace("DNS = 10.66.66.1\n", ""),
    )?;

    // When
    let config = parse_wireguard_config(&config_path.to_string_lossy()).await?;

    // Then
    assert_eq!(config.dns_servers, Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn fails_when_the_peer_section_is_missing() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        "[Interface]\nPrivateKey = ERERERERERERERERERERERERERERERERERERERERERE=\nAddress = 10.66.66.2/24, fd86:ea04:1111::2/128\n",
    )?;

    // When
    let message = parse_wireguard_config(&config_path.to_string_lossy())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "missing required field: [Peer] section");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_private_key_is_not_base64() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        CLIENT_CONFIG.replace(
            "PrivateKey = ERERERERERERERERERERERERERERERERERERERERERE=",
            "PrivateKey = not base64!",
        ),
    )?;

    // When
    let message = parse_wireguard_config(&config_path.to_string_lossy())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid PrivateKey in the WireGuard config");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_endpoint_has_no_port() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        CLIENT_CONFIG.replace("Endpoint = 203.0.113.10:51820", "Endpoint = 203.0.113.10"),
    )?;

    // When
    let message = parse_wireguard_config(&config_path.to_string_lossy())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid Endpoint in the WireGuard config");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_interface_has_no_ipv6_address() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("server.conf");
    write(
        &config_path,
        CLIENT_CONFIG.replace(
            "Address = 10.66.66.2/24, fd86:ea04:1111::2/128",
            "Address = 10.66.66.2/24",
        ),
    )?;

    // When
    let message = parse_wireguard_config(&config_path.to_string_lossy())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "missing required field: IPv6 address");
    Ok(())
}

#[tokio::test]
async fn fails_when_the_file_does_not_exist() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let directory = tempdir()?;
    let config_path = directory.path().join("missing.conf");

    // When
    let message = parse_wireguard_config(&config_path.to_string_lossy())
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "failed to read the WireGuard config file");
    Ok(())
}
