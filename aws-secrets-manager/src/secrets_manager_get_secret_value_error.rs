use momento_functions_bytes::encoding::ExtractError;

use crate::SecretsError;

/// An error occurred while retrieving a secret from Secrets Manager.
#[derive(Debug, thiserror::Error)]
pub enum SecretsManagerGetSecretValueError<TError>
where
    TError: ExtractError,
{
    /// The value could not be extracted with the provided implementation.
    #[error("Failed to extract value.")]
    ExtractFailed {
        /// The underlying extract error.
        cause: TError,
    },
    /// An error occurred when calling the host Secrets Manager interface.
    #[error(transparent)]
    SecretsManagerError(#[from] SecretsError),
}
