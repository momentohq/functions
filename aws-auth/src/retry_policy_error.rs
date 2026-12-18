use crate::wit::momento::aws_auth::aws_auth;

/// A [`RetryPolicy`](crate::RetryPolicy) the host refused.
#[derive(Debug, thiserror::Error)]
pub enum RetryPolicyError {
    /// A custom retry policy was out of range.
    #[error("invalid retry policy: {0}")]
    Invalid(String),
}

impl From<aws_auth::RetryPolicyError> for RetryPolicyError {
    fn from(e: aws_auth::RetryPolicyError) -> Self {
        match e {
            aws_auth::RetryPolicyError::Invalid(s) => RetryPolicyError::Invalid(s),
        }
    }
}
