//! Host interfaces for working with AWS S3.
//!
//! This crate provides an [`S3Client`] for putting and getting objects in S3,
//! using Momento's host-provided AWS communication channel.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod client;
mod error;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use client::{
    GetObjectResponse, PutObjectRequest, PutObjectResponse, S3Client, S3GetError, S3PutError,
};
pub use error::S3Error;

pub use momento_functions_aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy, RetryPolicyError, provider,
};
