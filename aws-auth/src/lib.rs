//! Host interfaces for AWS authentication in Momento Functions.
//!
//! This crate provides the [`CredentialsProvider`] used to authenticate with AWS services
//! (S3, DynamoDB, Lambda, Secrets Manager) via Momento's host interfaces. Momento federates
//! into the IAM role you name, so no long-lived credentials ever enter your function.

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use wit::momento::aws_auth::aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy,
};

/// The retry policy handed to a client was not valid.
///
/// This mirrors the host's error so that it can be used with `?` and `std::error::Error`.
#[derive(Debug, thiserror::Error)]
pub enum RetryPolicyError {
    /// The policy was rejected; the message says why.
    #[error("invalid retry policy: {0}")]
    Invalid(String),
}

impl From<wit::momento::aws_auth::aws_auth::RetryPolicyError> for RetryPolicyError {
    fn from(error: wit::momento::aws_auth::aws_auth::RetryPolicyError) -> Self {
        match error {
            wit::momento::aws_auth::aws_auth::RetryPolicyError::Invalid(message) => {
                Self::Invalid(message)
            }
        }
    }
}

/// Get credentials from an IAM role that Momento federates into.
///
/// ```rust,no_run
/// use momento_functions_aws_auth::provider;
///
/// match provider("arn:aws:iam::123456789012:role/my-role", "us-east-1") {
///     Ok(_credentials) => {}
///     Err(e) => eprintln!("failed to build credentials: {e}"),
/// }
/// ```
pub fn provider(role_arn: &str, region: &str) -> Result<CredentialsProvider, AuthError> {
    CredentialsProvider::new(role_arn, region)
}
