use thiserror::Error;

use crate::wit::momento::valkey::valkey;

/// An error returned by Momento when getting a client or running a command.
///
/// Valkey's own error replies, such as `WRONGTYPE`, are not errors here. They
/// come back as [`crate::Value::SimpleError`].
#[derive(Debug, Error)]
pub enum ValkeyError {
    /// No managed cluster with this name exists in the function's account.
    #[error("cluster not found")]
    ClusterNotFound,
    /// No database with this name exists in the function's account.
    #[error("database not found")]
    DatabaseNotFound,
    /// The command is unknown or unsupported, or its arguments are malformed.
    #[error("invalid command: {0}")]
    InvalidCommand(String),
    /// The command is not enabled, or the function lacks permission to run it.
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    /// Valkey didn't answer within the allotted time.
    #[error("valkey timed out")]
    Timeout,
    /// The request failed for some other reason.
    #[error("valkey error: {0}")]
    Other(String),
}

impl From<valkey::ValkeyError> for ValkeyError {
    fn from(error: valkey::ValkeyError) -> Self {
        match error {
            valkey::ValkeyError::ClusterNotFound => ValkeyError::ClusterNotFound,
            valkey::ValkeyError::DatabaseNotFound => ValkeyError::DatabaseNotFound,
            valkey::ValkeyError::InvalidCommand(message) => ValkeyError::InvalidCommand(message),
            valkey::ValkeyError::PermissionDenied(message) => {
                ValkeyError::PermissionDenied(message)
            }
            valkey::ValkeyError::Timeout => ValkeyError::Timeout,
            valkey::ValkeyError::Other(message) => ValkeyError::Other(message),
        }
    }
}
