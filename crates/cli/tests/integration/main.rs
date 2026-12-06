#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test crate is only ever compiled as a test"
)]

mod listing;
mod namespace;
mod session;
mod spawning;
mod support;
mod terminating;
mod usage;
