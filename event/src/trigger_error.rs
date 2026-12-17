use crate::{TriggerLimit, wit::momento::event::event};

/// An error returned when triggering an Event Function.
#[derive(Debug, thiserror::Error)]
pub enum TriggerError {
    /// The function does not exist.
    #[error("function not found")]
    FunctionNotFound,
    /// Your function's execution role does not allow it to invoke the function.
    #[error("permission denied")]
    PermissionDenied,
    /// The event was refused because of a limit.
    #[error("limit exceeded: {0}")]
    LimitExceeded(TriggerLimit),
    /// A payload held on the host failed while it was being read.
    #[error("payload failed partway through")]
    Payload(#[source] std::io::Error),
    /// The event could not be triggered.
    #[error("internal error")]
    InternalError,
}

impl From<event::TriggerError> for TriggerError {
    fn from(error: event::TriggerError) -> Self {
        match error {
            event::TriggerError::FunctionNotFound => TriggerError::FunctionNotFound,
            event::TriggerError::PermissionDenied => TriggerError::PermissionDenied,
            event::TriggerError::LimitExceeded(limit) => TriggerError::LimitExceeded(limit.into()),
            event::TriggerError::Payload(error) => TriggerError::Payload(error.into()),
            event::TriggerError::InternalError => TriggerError::InternalError,
        }
    }
}
