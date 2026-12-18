//! Host interfaces for working with AWS Secrets Manager.
//!
//! This crate provides a [`SecretsManagerClient`] for retrieving secrets from
//! AWS Secrets Manager, using Momento's host-provided AWS communication channel.
//!
//! Functions use `wasm32-wasip2` as the target architecture.
//! They use the [WIT](https://component-model.bytecodealliance.org/design/wit.html) [Component Model](https://component-model.bytecodealliance.org/)
//! to describe the ABI.

mod client;
mod get_secret_value_request;
mod secrets_error;
mod secrets_manager_get_secret_value_error;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use client::SecretsManagerClient;
pub use get_secret_value_request::GetSecretValueRequest;
pub use secrets_error::SecretsError;
pub use secrets_manager_get_secret_value_error::SecretsManagerGetSecretValueError;

pub use momento_functions_aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy, RetryPolicyError,
};
