use std::time::Duration;

use momento_functions_bytes::{Data, encoding::Extract};

use crate::EventEnvironment;
use crate::wit::momento::event_function::types::{
    Event, EventError as WitEventError, RetryRequest,
};

/// How a handler reports that it did not finish the event.
#[derive(Debug, thiserror::Error)]
pub enum EventError {
    /// The event failed and is not retried.
    #[error("event failed: {}", .0.as_deref().unwrap_or("no message"))]
    Failed(Option<String>),
    /// A transient failure. The host retries up to the function's attempt limit, then treats
    /// it as [`EventError::Failed`]. Best-effort functions are never retried.
    #[error("event should be retried: {}", note.as_deref().unwrap_or("no note"))]
    Retry {
        /// A note recorded with the failure.
        note: Option<String>,
        /// The minimum wait before the next attempt. The host may wait longer.
        delay: Option<Duration>,
    },
}

impl EventError {
    /// Fail the event without retrying, with a message.
    pub fn failed(message: impl Into<String>) -> Self {
        Self::Failed(Some(message.into()))
    }

    /// Ask for the event to be delivered again.
    pub fn retry() -> Self {
        Self::Retry {
            note: None,
            delay: None,
        }
    }

    /// Set the minimum wait before the next attempt. Has no effect on [`EventError::Failed`].
    pub fn with_delay(mut self, minimum: Duration) -> Self {
        if let Self::Retry { delay, .. } = &mut self {
            *delay = Some(minimum);
        }
        self
    }
}

impl From<EventError> for WitEventError {
    fn from(error: EventError) -> Self {
        match error {
            EventError::Failed(message) => WitEventError::Failed(message),
            EventError::Retry { note, delay } => WitEventError::Retry(RetryRequest {
                note,
                delay_ms: delay.map(|delay| u32::try_from(delay.as_millis()).unwrap_or(u32::MAX)),
            }),
        }
    }
}

/// Values returned by a function implemented with the [`event_handler!`](crate::event_handler!) macro must implement this trait.
pub trait IntoEventResult {
    fn into_event_result(self) -> Result<Option<String>, EventError>;
}

impl IntoEventResult for () {
    fn into_event_result(self) -> Result<Option<String>, EventError> {
        Ok(None)
    }
}

impl IntoEventResult for Option<String> {
    fn into_event_result(self) -> Result<Option<String>, EventError> {
        Ok(self)
    }
}

impl<E: std::fmt::Display> IntoEventResult for Result<(), E> {
    fn into_event_result(self) -> Result<Option<String>, EventError> {
        self.map(|()| None)
            .map_err(|e| EventError::Failed(Some(e.to_string())))
    }
}

impl IntoEventResult for Result<Option<String>, EventError> {
    fn into_event_result(self) -> Result<Option<String>, EventError> {
        self
    }
}

/// Create a handler for a Momento event function.
///
/// Your handler receives any type for which [`Extract`](momento_functions_bytes::encoding::Extract)
/// is implemented. It may return `()`, `Option<String>`, `Result<(), E>`, or
/// `Result<Option<String>, EventError>`. On payload extraction failure, the event fails with the
/// error message. Use [`EventEnvironment`](crate::EventEnvironment) for the event id and attempt.
///
/// **Raw bytes:**
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::event_handler;
///
/// event_handler!(triggered);
/// fn triggered(_payload: Data) {}
/// ```
///
/// **Typed JSON, retrying transient failures:**
/// ```rust
/// use momento_functions_bytes::encoding::Json;
/// use momento_functions_guest_event::{EventEnvironment, EventError, event_handler};
///
/// #[derive(serde::Deserialize)]
/// struct Request { name: String }
///
/// event_handler!(triggered);
/// fn triggered(Json(request): Json<Request>) -> Result<Option<String>, EventError> {
///     if request.name.is_empty() && EventEnvironment::load().attempt() < 3 {
///         return Err(EventError::retry());
///     }
///     Ok(None)
/// }
/// ```
#[macro_export]
macro_rules! event_handler {
    ($handler: ident) => {
        struct EventFunction;
        $crate::wit::export_event_function!(EventFunction with_types_in $crate::wit);

        #[automatically_derived]
        impl $crate::wit::exports::momento::event_function::handler::Guest
            for EventFunction
        {
            fn handle(
                event: $crate::wit::momento::event_function::types::Event,
            ) -> Result<
                Option<String>,
                $crate::wit::momento::event_function::types::EventError,
            > {
                $crate::handle_template(event, $handler)
            }
        }
    };
}

/// Internal helper for the `event_handler!` macro.
#[doc(hidden)]
pub fn handle_template<TExtract, TResult: IntoEventResult>(
    event: Event,
    handler: fn(TExtract) -> TResult,
) -> Result<Option<String>, WitEventError>
where
    TExtract: Extract,
{
    EventEnvironment::set_from(&event);
    match TExtract::extract(Data::from(event.payload)) {
        Ok(payload) => handler(payload).into_event_result().map_err(Into::into),
        Err(error) => Err(WitEventError::Failed(Some(format!(
            "Failed to extract event payload: {error}"
        )))),
    }
}

const _: fn() = || {
    fn assert<T: Send + Sync + std::error::Error + 'static>() {}
    assert::<EventError>();
};
