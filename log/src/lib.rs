//! `log` adapter for Momento Functions
//!
//! This crate adapts [`log`](https://docs.rs/log) to Momento Functions. `log` is a standard
//! logging crate used widely across the ecosystem.
//!
//! Where your logs go, and at what level, is part of your function's configuration rather
//! than its code. Call [`init`] at the start of your function, then log as usual:
//!
//! ```rust,no_run
//! momento_functions_host_log::init();
//! log::info!("hello from my function");
//! ```
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod host_log;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use host_log::init;
