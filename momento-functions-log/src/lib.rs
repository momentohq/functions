//! `log` adapter for Momento Functions.
//!
//! This crate adapts [`log`](https://docs.rs/log) to Momento Functions. It is the stable name
//! for [`momento-functions-host-log`](momento_functions_host_log), which implements the adapter
//! on top of the host's `log` interface. Call [`init`] once when your function starts and use the
//! `log` macros as usual.
//!
//! Log destinations and levels are configured on the function in the control plane, not in code.

pub use momento_functions_host_log::init;
