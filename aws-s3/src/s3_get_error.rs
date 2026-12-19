use momento_functions_bytes::encoding::ExtractError;

use crate::S3Error;

/// An error occurred while getting an object from S3.
#[derive(Debug, thiserror::Error)]
pub enum S3GetError<TError>
where
    TError: ExtractError,
{
    /// The value could not be extracted with the provided implementation.
    #[error("Failed to extract value.")]
    ExtractFailed {
        /// The underlying extract error.
        cause: TError,
    },
    /// An error occurred when calling the host S3 interface.
    #[error(transparent)]
    S3Error(#[from] S3Error),
}
