use momento_functions_bytes::encoding::EncodeError;

use crate::S3Error;

/// An error occurred while putting an object to S3.
#[derive(Debug, thiserror::Error)]
pub enum S3PutError<TError>
where
    TError: EncodeError,
{
    /// An error occurred while encoding the provided payload.
    #[error("Failed to encode payload.")]
    EncodeFailed {
        /// The underlying encode error.
        cause: TError,
    },
    /// An error occurred when calling the host S3 interface.
    #[error(transparent)]
    S3Error(#[from] S3Error),
}
