#![forbid(unsafe_code)]

mod auth;
mod client;
mod credentials;
mod endpoints;
mod error;
mod identity;
mod image;
mod instance;
mod network;
mod permissions;
mod pricing;
mod provider;
mod regions;
mod state;
mod steps;

pub use credentials::AwsCredentials;
pub use endpoints::AwsEndpoints;
pub use identity::{resolve_account_id, resolve_account_id_with_endpoints};
pub use provider::AwsProvider;
