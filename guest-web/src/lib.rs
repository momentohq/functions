//! Guest bindings for Momento Web Functions.
//!
//! This crate provides the [`invoke!`] macro for implementing a Momento Web Function:
//! a function invoked by an HTTP request, which answers with an HTTP response.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod body_writer;
mod from_web_request;
mod into_web_response;
mod method;
mod responder;
mod response;
mod response_error;
mod sse_event;
mod sse_writer;
mod streaming_outcome;
mod web_handler;
mod web_request;
/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use body_writer::BodyWriter;
pub use from_web_request::{FromWebRequest, ViaBody, ViaRequest};
pub use into_web_response::IntoWebResponse;
pub use method::Method;
pub use responder::Responder;
pub use response::WebError;
pub use response::WebResponse;
pub use response::WebResult;
pub use response_error::ResponseError;
pub use sse_event::SseEvent;
pub use sse_writer::SseWriter;
pub use streaming_outcome::StreamingOutcome;
pub use web_handler::WebHandler;
pub use web_request::WebRequest;
