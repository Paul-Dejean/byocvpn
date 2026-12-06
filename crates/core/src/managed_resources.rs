use std::{
    collections::HashMap,
    env::var,
    fmt::{Display, Formatter, Result as FmtResult},
};

use crate::error::{ConfigurationError, Result};

pub const NAMESPACE_ENVIRONMENT_VARIABLE: &str = "BYOCVPN_NAMESPACE";
pub const MANAGED_BY_TAG_KEY: &str = "created-by";
pub const SPAWN_ID_TAG_KEY: &str = "byocvpn-spawn-id";
pub const WIREGUARD_PORT: u16 = 51820;
pub const ANY_IPV4_CIDR: &str = "0.0.0.0/0";
pub const ANY_IPV6_CIDR: &str = "::/0";

const DEFAULT_NAMESPACE: &str = "byocvpn";
const MAXIMUM_NAMESPACE_LENGTH: usize = 24;
const NAMESPACE_FIELD: &str = "namespace";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceNamespace {
    name: String,
}

impl ResourceNamespace {
    pub fn new(name: &str) -> Result<Self> {
        validate_namespace_name(name)?;
        Ok(Self {
            name: name.to_string(),
        })
    }

    pub fn from_environment() -> Result<Self> {
        match var(NAMESPACE_ENVIRONMENT_VARIABLE) {
            Ok(name) if !name.is_empty() => Self::new(&name),
            _ => Ok(Self::default()),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.name
    }

    pub fn build_resource_name(&self, suffix: &str) -> String {
        format!("{}-{suffix}", self.name)
    }

    pub fn build_managed_tags(&self) -> HashMap<String, String> {
        HashMap::from([(MANAGED_BY_TAG_KEY.to_string(), self.name.clone())])
    }
}

impl Default for ResourceNamespace {
    fn default() -> Self {
        Self {
            name: DEFAULT_NAMESPACE.to_string(),
        }
    }
}

impl Display for ResourceNamespace {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(&self.name)
    }
}

fn validate_namespace_name(name: &str) -> Result<()> {
    find_namespace_problem(name).map_or(Ok(()), |reason| {
        Err(ConfigurationError::InvalidValue {
            field: NAMESPACE_FIELD,
            reason,
        }
        .into())
    })
}

fn find_namespace_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        Some("it must not be empty")
    } else if name.len() > MAXIMUM_NAMESPACE_LENGTH {
        Some("it must be at most 24 characters long")
    } else if !name.starts_with(|first: char| first.is_ascii_lowercase()) {
        Some("it must start with a lowercase letter")
    } else if name.ends_with('-') {
        Some("it must not end with a hyphen")
    } else if !name.chars().all(is_namespace_character) {
        Some("it may only contain lowercase letters, digits and hyphens")
    } else {
        None
    }
}

const fn is_namespace_character(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}

#[cfg(test)]
mod tests;
