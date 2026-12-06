#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test crate is only ever compiled as a test"
)]

mod app_restart;
mod idle_servers;
mod server_costs;
mod server_lifecycle;
mod server_startup;
mod several_clouds;
mod support;
