#![forbid(unsafe_code)]

mod account;
mod arm_resource;
mod auth;
mod client;
mod credentials;
mod endpoints;
mod error;
mod image;
mod instance;
mod models;
mod network;
mod permissions;
mod pricing;
mod provider;
mod regions;
mod resource_operations;
mod state;
mod steps;

pub use auth::AccessTokenSource;
pub use credentials::AzureCredentials;
pub use endpoints::AzureEndpoints;
pub use provider::AzureProvider;
