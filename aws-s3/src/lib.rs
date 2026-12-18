//! Host interfaces for working with AWS S3.
//!
//! This crate provides an [`S3Client`] for putting and getting objects in S3,
//! using Momento's host-provided AWS communication channel.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod client;
mod get_object_response;
mod put_object_request;
mod put_object_response;
mod s3_error;
mod s3_get_error;
mod s3_put_error;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use client::S3Client;
pub use get_object_response::GetObjectResponse;
pub use put_object_request::PutObjectRequest;
pub use put_object_response::PutObjectResponse;
pub use s3_error::S3Error;
pub use s3_get_error::S3GetError;
pub use s3_put_error::S3PutError;

pub use momento_functions_aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy, RetryPolicyError,
};
