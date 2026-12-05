#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test crate is only ever compiled as a test"
)]
#![expect(
    clippy::significant_drop_tightening,
    reason = "the daemon must keep running until the assertions have looked at the machine"
)]

mod connect;
mod disconnect;
mod lockdown;
#[cfg(target_os = "linux")]
mod security;
mod session;
mod startup;
mod support;
