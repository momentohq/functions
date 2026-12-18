use crate::wit::momento::aws_ddb::aws_ddb;

/// An error returned by the host DynamoDB interface.
#[derive(Debug, thiserror::Error)]
pub enum DdbError {
    /// The request was not authorized. Not retryable without changing credentials or permissions.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The request was malformed. Not retryable without changing the request.
    #[error("malformed request: {0}")]
    Malformed(String),
    /// The request failed for some other reason.
    #[error("DynamoDB request failed: {0}")]
    Other(String),
    /// DynamoDB is throttling requests. Transient; back off and retry.
    #[error("DynamoDB throttled the request: {0}")]
    Throttled(String),
}

impl From<aws_ddb::DdbError> for DdbError {
    fn from(e: aws_ddb::DdbError) -> Self {
        match e {
            aws_ddb::DdbError::Unauthorized(s) => DdbError::Unauthorized(s),
            aws_ddb::DdbError::Malformed(s) => DdbError::Malformed(s),
            aws_ddb::DdbError::Other(s) => DdbError::Other(s),
            aws_ddb::DdbError::Throttled(s) => DdbError::Throttled(s),
        }
    }
}
