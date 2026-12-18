use crate::{CacheLimit, wit::momento::serverless_cache::types};

/// An error returned by the cache.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CacheError {
    /// No cache with this name exists in your account.
    #[error("cache not found")]
    CacheNotFound,
    /// Your function's execution role does not allow this operation on this cache.
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    /// The call was refused because of a limit.
    #[error("limit exceeded: {0}")]
    LimitExceeded(CacheLimit),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("failed precondition: {0}")]
    FailedPrecondition(String),
    #[error("timed out")]
    Timeout,
    #[error("request cancelled")]
    RequestCancelled,
    #[error("internal error")]
    InternalError,
}

impl From<types::Error> for CacheError {
    fn from(error: types::Error) -> Self {
        match error {
            types::Error::CacheNotFound => CacheError::CacheNotFound,
            types::Error::PermissionDenied(message) => CacheError::PermissionDenied(message),
            types::Error::LimitExceeded(limit) => CacheError::LimitExceeded(limit.into()),
            types::Error::InvalidArgument(message) => CacheError::InvalidArgument(message),
            types::Error::FailedPrecondition(message) => CacheError::FailedPrecondition(message),
            types::Error::Timeout => CacheError::Timeout,
            types::Error::RequestCancelled => CacheError::RequestCancelled,
            types::Error::InternalError => CacheError::InternalError,
        }
    }
}
