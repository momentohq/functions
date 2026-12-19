use crate::wit::momento::aws_secrets::aws_secrets;

/// An error returned by the host Secrets Manager interface.
#[derive(Debug, thiserror::Error)]
pub enum SecretsError {
    /// The secret does not exist.
    #[error("secret not found")]
    NotFound,
    /// The request was not authorized. Not retryable without changing credentials or permissions.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The request was malformed. Not retryable without changing the request.
    #[error("malformed request: {0}")]
    Malformed(String),
    /// The request failed for some other reason.
    #[error("Secrets Manager request failed: {0}")]
    Other(String),
}

impl From<aws_secrets::SecretsError> for SecretsError {
    fn from(e: aws_secrets::SecretsError) -> Self {
        match e {
            aws_secrets::SecretsError::NotFound => SecretsError::NotFound,
            aws_secrets::SecretsError::Unauthorized(s) => SecretsError::Unauthorized(s),
            aws_secrets::SecretsError::Malformed(s) => SecretsError::Malformed(s),
            aws_secrets::SecretsError::Other(s) => SecretsError::Other(s),
        }
    }
}
