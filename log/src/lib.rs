//! `log` adapter for Momento Functions
//!
//! This crate adapts [`log`](https://docs.rs/log) to Momento Functions. `log` is a standard
//! logging crate used widely across the ecosystem.
//!
//! Log destinations and levels come from the function's configuration in the control plane and
//! apply from the start of every invocation. Call [`init`] once when your function starts, then
//! use the `log` macros as usual. Messages the host would drop are never formatted.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod host_logging;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use host_logging::init;
