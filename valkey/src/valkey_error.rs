use crate::wit::momento::valkey::valkey;

/// Why the host did not give back a reply from Valkey.
///
/// An error from Valkey itself, such as `WRONGTYPE`, is only here for a managed cluster, as
/// [`ValkeyError::Other`]. For a database, see [`CommandError::Reply`](crate::CommandError::Reply).
#[derive(Debug, thiserror::Error)]
pub enum ValkeyError {
    /// No managed cluster with this name exists in your account.
    #[error("cluster not found")]
    ClusterNotFound,
    /// No database with this name exists in your account.
    #[error("database not found")]
    DatabaseNotFound,
    /// The command is unknown or unsupported, or its arguments are malformed.
    #[error("invalid command: {0}")]
    InvalidCommand(String),
    /// The command is not enabled, or you lack permission to run it.
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    /// Valkey did not answer in time. The command may still have run.
    #[error("timed out waiting for valkey")]
    Timeout,
    /// The request failed for some other reason. The message is for people to read: it is
    /// not Valkey's exact wording, so do not match on it.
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
