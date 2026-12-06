#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test crate is only ever compiled as a test"
)]

mod creating_providers;
mod deleting_credentials;
mod listing_providers;
mod loading_credentials;
mod provider_identity;
mod saving_credentials;
mod support;
