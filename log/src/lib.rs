//! `log` adapter for Momento Functions
//!
//! This crate adapts [`log`](https://docs.rs/log) to Momento Functions. `log` is a standard
//! logging crate used widely across the ecosystem.
//!
//! Where your logs go, and at what level, is part of your function's configuration rather
//! than its code. Web and event functions install the adapter before your code runs, so
//! you log as usual:
//!
//! ```rust,no_run
//! log::info!("hello from my function");
//! ```
//!
//! If you turned off the `log` feature of `momento-functions-guest-web` or
//! `momento-functions-guest-event`, call [`init`] at the start of your function instead.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod host_log;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use host_log::init;
