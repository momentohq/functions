//! Guest bindings for Momento Event Functions.
//!
//! This crate provides the [`event!`] macro for implementing a Momento Event Function:
//! a function triggered with a payload, whose result goes to the host rather than
//! back to whoever triggered it.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod event;
mod event_failure;
mod event_handler;
mod from_event;
mod into_event_result;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use event::Event;
pub use event_failure::EventFailure;
pub use event_handler::EventHandler;
pub use from_event::{FromEvent, ViaEvent, ViaPayload};
pub use into_event_result::IntoEventResult;
