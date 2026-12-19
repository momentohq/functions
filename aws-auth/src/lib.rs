//! Host interfaces for AWS authentication in Momento Functions.
//!
//! A [`CredentialsProvider`] federates into an IAM role in your AWS account.
//! Pass it, with a [`RetryPolicy`], to an AWS client such as S3, DynamoDB or
//! Secrets Manager.
//!
//! ```rust,no_run
//! use momento_functions_aws_auth::{AuthError, CredentialsProvider};
//!
//! fn credentials() -> Result<CredentialsProvider, AuthError> {
//!     CredentialsProvider::new("arn:aws:iam::123456789012:role/my-role", "us-west-2")
//! }
//! ```
//!
//! The role's trust policy must allow Momento to assume it. Momento presents
//! `<momento account id>/<function id>` as the `sts:ExternalId`, so the trust
//! policy can admit a single function.

mod retry_policy_error;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use retry_policy_error::RetryPolicyError;
pub use wit::momento::aws_auth::aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy,
};
