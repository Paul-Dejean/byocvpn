#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{error::Error as StdError, net::SocketAddr, path::Path, str::FromStr};

use base64::{Engine, engine::general_purpose};
use handlebars::Handlebars;
use ini::{Ini, Properties};
use ipnet::IpNet;
use serde::Serialize;
use tokio::{fs, io::AsyncWriteExt};
use tracing::debug;

use crate::{
    cloud_provider::{CloudProviderName, InstanceInfo},
    error::{ConfigurationError, Result},
    storage::data_directory::locate_wireguard_config_file,
};

#[cfg(unix)]
const OWNER_ONLY_FILE_MODE: u32 = 0o600;

#[derive(Debug, PartialEq, Eq)]
pub struct WireguardConfig {
    pub instance_id: String,
    pub private_key: Vec<u8>,
    pub public_key: Vec<u8>,
    pub server_endpoint: SocketAddr,
    pub private_ipv4: IpNet,
    pub private_ipv6: IpNet,
    pub dns_servers: Vec<String>,
}

#[derive(Serialize)]
struct ClientConfigContext {
    client_private_key: String,
    server_public_key: String,
    server_ip_v4: String,
}

pub async fn parse_wireguard_config(config_path: &str) -> Result<WireguardConfig> {
    let instance_id = Path::new(config_path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(ToString::to_string)
        .ok_or(ConfigurationError::InvalidValue {
            field: "filename",
            reason: "unable to extract the instance id",
        })?;

    let config =
        Ini::load_from_file(config_path).map_err(ConfigurationError::WireguardConfigFile)?;

    let interface = require_section(&config, "Interface")?;
    let peer = require_section(&config, "Peer")?;

    let private_key = decode_base64(require_field(interface, "PrivateKey")?, "PrivateKey")?;
    let public_key = decode_base64(require_field(peer, "PublicKey")?, "PublicKey")?;
    let server_endpoint: SocketAddr = parse_value(require_field(peer, "Endpoint")?, "Endpoint")?;

    let addresses = require_field(interface, "Address")?
        .split(',')
        .map(|address| parse_value::<IpNet>(address.trim(), "Address"))
        .collect::<Result<Vec<_>>>()?;

    let private_ipv4 = *addresses
        .iter()
        .find(|ip| ip.addr().is_ipv4())
        .ok_or_else(|| ConfigurationError::MissingField {
            field: "IPv4 address".to_string(),
        })?;
    let private_ipv6 = *addresses
        .iter()
        .find(|ip| ip.addr().is_ipv6())
        .ok_or_else(|| ConfigurationError::MissingField {
            field: "IPv6 address".to_string(),
        })?;

    let dns_servers = parse_dns_servers_from_interface_section(interface);

    debug!(
        "parsed WireGuard config: server_endpoint={server_endpoint}, private_ipv4={private_ipv4}, private_ipv6={private_ipv6}, dns_servers={dns_servers:?}"
    );

    Ok(WireguardConfig {
        instance_id,
        private_key,
        public_key,
        server_endpoint,
        private_ipv4,
        private_ipv6,
        dns_servers,
    })
}

pub async fn write_client_config(
    data_directory: &Path,
    provider_name: &CloudProviderName,
    region: &str,
    instance: &InstanceInfo,
    client_private_key: &str,
    server_public_key: &str,
) -> Result<()> {
    let client_config = generate_client_config(
        client_private_key,
        server_public_key,
        &instance.public_ip_v4,
    )?;

    let wireguard_file_path =
        locate_wireguard_config_file(data_directory, provider_name, region, &instance.id).await?;

    let mut file = fs::File::create(wireguard_file_path.clone())
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "create",
            path: wireguard_file_path.clone(),
            source,
        })?;
    file.write_all(client_config.as_bytes())
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "write",
            path: wireguard_file_path.clone(),
            source,
        })?;

    #[cfg(unix)]
    restrict_file_permissions(&wireguard_file_path).await?;

    if let Some(path_str) = wireguard_file_path.to_str() {
        debug!(path = %path_str, "client config written");
    }

    Ok(())
}

pub fn generate_client_config(
    client_private_key: &str,
    server_public_key: &str,
    server_ip_v4: &str,
) -> Result<String> {
    let template_text = include_str!("templates/client_config.hbs");

    let context = ClientConfigContext {
        client_private_key: client_private_key.to_string(),
        server_public_key: server_public_key.to_string(),
        server_ip_v4: server_ip_v4.to_string(),
    };

    let handlebars_registry = Handlebars::new();

    let config = handlebars_registry
        .render_template(template_text, &context)
        .map_err(ConfigurationError::TemplateRender)?;
    debug!("wireGuard client config generated for server IP: {server_ip_v4}");
    Ok(config)
}

#[cfg(unix)]
async fn restrict_file_permissions(path: &Path) -> Result<()> {
    let metadata = fs::metadata(path)
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "read metadata of",
            path: path.to_path_buf(),
            source,
        })?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(OWNER_ONLY_FILE_MODE);
    fs::set_permissions(path, permissions)
        .await
        .map_err(|source| ConfigurationError::DataFile {
            operation: "set permissions on",
            path: path.to_path_buf(),
            source,
        })?;
    Ok(())
}

fn require_section<'a>(config: &'a Ini, name: &str) -> Result<&'a Properties> {
    config.section(Some(name)).ok_or_else(|| {
        ConfigurationError::MissingField {
            field: format!("[{name}] section"),
        }
        .into()
    })
}

fn require_field<'a>(section: &'a Properties, field: &str) -> Result<&'a str> {
    section.get(field).ok_or_else(|| {
        ConfigurationError::MissingField {
            field: field.to_string(),
        }
        .into()
    })
}

fn decode_base64(value: &str, field: &'static str) -> Result<Vec<u8>> {
    general_purpose::STANDARD.decode(value).map_err(|error| {
        ConfigurationError::InvalidWireguardField {
            field,
            source: Box::new(error),
        }
        .into()
    })
}

fn parse_value<T: FromStr>(value: &str, field: &'static str) -> Result<T>
where
    T::Err: StdError + Send + Sync + 'static,
{
    value.parse().map_err(|error| {
        ConfigurationError::InvalidWireguardField {
            field,
            source: Box::new(error),
        }
        .into()
    })
}

fn parse_dns_servers_from_interface_section(interface_section: &Properties) -> Vec<String> {
    let Some(value) = interface_section.get("DNS") else {
        return Vec::new();
    };
    value
        .split(|character: char| character == ',' || character.is_whitespace())
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod tests;
