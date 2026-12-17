//! Host interfaces for working with AWS Lambda.
//!
//! This crate provides a [`LambdaClient`] for invoking Lambda functions, using Momento's
//! host-provided AWS communication channel.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod client;
mod request;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use client::{InvokeResponse, LambdaClient, LambdaError};
pub use request::InvokeRequest;

pub use momento_functions_aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy, RetryPolicyError, provider,
};
