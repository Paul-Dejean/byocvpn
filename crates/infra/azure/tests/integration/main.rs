#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test crate is only ever compiled as a test"
)]

mod access_token;
mod async_operations;
mod listing;
mod namespace;
mod permissions;
mod pricing;
mod region_setup;
mod regions;
mod spawning;
mod steps;
mod support;
mod termination;
