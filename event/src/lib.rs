//! Host interfaces for triggering Momento Event Functions.
//!
//! This crate provides a function for triggering an Event Function by name,
//! fire-and-forget.

mod trigger;
mod trigger_error;
mod trigger_limit;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use trigger::trigger;
pub use trigger_error::TriggerError;
pub use trigger_limit::TriggerLimit;
