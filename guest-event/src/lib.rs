//! Guest bindings for Momento event functions.
//!
//! This crate provides the [`event_handler!`] macro for implementing an event function. An event
//! function receives a payload from [`momento-functions-event`'s `trigger`] and reports success
//! or failure back to the host, which can retry transient failures.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.
//!
//! [`momento-functions-event`'s `trigger`]: https://docs.rs/momento-functions-event

mod event_environment;
mod function_event;
/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use event_environment::EventEnvironment;
pub use function_event::{EventError, IntoEventResult, handle_template};
