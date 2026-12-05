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
#[cfg(target_os = "linux")]
mod leaks;
mod lockdown;
mod session_restore;
mod startup;
mod support;
#[cfg(target_os = "linux")]
mod tunnel_drop;
