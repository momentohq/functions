//! Host interface for triggering Momento event functions.
//!
//! [`trigger`] hands a payload to another function's event handler and returns the event id.
//! The target function is written with
//! [`momento-functions-guest-event`](https://docs.rs/momento-functions-guest-event).
//!
//! Functions use `wasm32-wasip2` as the target architecture.

mod trigger;
/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use trigger::{TriggerError, TriggerLimit, trigger};
