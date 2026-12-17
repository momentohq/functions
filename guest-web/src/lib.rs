//! Guest bindings for Momento Web Functions.
//!
//! Use [`invoke!`] for the common case of a function that takes a request body and returns
//! a response, or [`web_handler!`] when you need the whole request or want to stream the
//! response.
//!
//! Functions use `wasm32-wasip2` as the target architecture.

mod function_web;
mod into_web_response;
mod request;
mod responder;
mod response;
mod web_environment;
/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use function_web::{invoke_template, web_handler_template};
pub use into_web_response::IntoWebResponse;
pub use request::WebRequest;
pub use responder::{BodyWriter, Responder, SseEvent, SseWriter};
pub use response::{ResponseError, WebError, WebResponse, WebResult};
pub use web_environment::WebEnvironment;
