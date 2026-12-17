use momento_functions_bytes::Data;

use crate::wit::momento::event::event as wit_event;

/// Fire-and-forget: hand `payload` to the event handler of `function` and return the event id.
///
/// Returning `Ok` means the payload was accepted (and durably stored, for at-least-once
/// functions). A [`Data`] payload still on the host is read to the end by the host.
/// Delivery mode is set on the event function, not per call.
///
/// ```rust,no_run
/// use momento_functions_event::trigger;
///
/// match trigger("my-event-function", "hello") {
///     Ok(event_id) => println!("triggered {event_id}"),
///     Err(e) => eprintln!("failed to trigger: {e}"),
/// }
/// ```
pub fn trigger(
    function_name: impl AsRef<str>,
    payload: impl Into<Data>,
) -> Result<String, TriggerError> {
    Ok(wit_event::trigger(
        function_name.as_ref(),
        payload.into().into(),
    )?)
}

/// Which limit rejected a trigger.
#[derive(Debug)]
pub enum TriggerLimit {
    /// The target function is already running its maximum concurrent invocations.
    Concurrency,
    /// The payload exceeded the event payload size limit, in bytes.
    PayloadSize(u64),
    /// Events are being triggered faster than the account's event rate limit.
    Rate,
    /// The target function's at-least-once backlog is full.
    Backlog,
}

impl std::fmt::Display for TriggerLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Concurrency => write!(f, "the function is at its concurrency limit"),
            Self::PayloadSize(limit) => write!(f, "the payload exceeds {limit} bytes"),
            Self::Rate => write!(f, "the account's event rate limit was exceeded"),
            Self::Backlog => write!(f, "the function's event backlog is full"),
        }
    }
}

/// An error while triggering an event.
#[derive(Debug, thiserror::Error)]
pub enum TriggerError {
    /// No function with this name exists in the account.
    #[error("function not found")]
    FunctionNotFound,
    /// The caller's execution role doesn't allow invoking this function.
    #[error("permission denied")]
    PermissionDenied,
    /// A limit rejected the event.
    #[error("limit exceeded: {0}")]
    LimitExceeded(TriggerLimit),
    /// A buffer payload failed while the host was reading it.
    #[error("failed to read the payload: {0}")]
    Payload(std::io::Error),
    /// An internal error occurred within Momento.
    #[error("internal error")]
    InternalError,
}

impl From<wit_event::Limit> for TriggerLimit {
    fn from(limit: wit_event::Limit) -> Self {
        match limit {
            wit_event::Limit::Concurrency => Self::Concurrency,
            wit_event::Limit::PayloadSize(limit) => Self::PayloadSize(limit),
            wit_event::Limit::Rate => Self::Rate,
            wit_event::Limit::Backlog => Self::Backlog,
        }
    }
}

impl From<wit_event::TriggerError> for TriggerError {
    fn from(error: wit_event::TriggerError) -> Self {
        match error {
            wit_event::TriggerError::FunctionNotFound => Self::FunctionNotFound,
            wit_event::TriggerError::PermissionDenied => Self::PermissionDenied,
            wit_event::TriggerError::LimitExceeded(limit) => Self::LimitExceeded(limit.into()),
            wit_event::TriggerError::Payload(error) => Self::Payload(error.into()),
            wit_event::TriggerError::InternalError => Self::InternalError,
        }
    }
}

const _: fn() = || {
    fn assert<T: Send + Sync + std::error::Error + 'static>() {}
    assert::<TriggerError>();
};
