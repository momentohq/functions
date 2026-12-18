//! Host interfaces for making HTTP requests from Momento Functions.
//!
//! This crate provides a typed API for sending HTTP requests, with support
//! for custom headers, streamed request bodies, and federated AWS authorization.

mod authorization;
mod http_error;
mod iam_role;
mod invoke;
mod method;
mod request;
mod response;
pub mod sse;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use authorization::Authorization;
pub use http_error::HttpError;
pub use iam_role::IamRole;
pub use invoke::invoke;
pub use method::Method;
pub use momento_functions_bytes::{Data, Fields};
pub use request::Request;
pub use response::Response;
