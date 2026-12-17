use std::time::Duration;

use crate::wit::momento::event_function::types;

/// How an event function reports that it did not handle its event.
///
/// Any displayable error converts into [EventError::Failed] with its text as the
/// note, so you can use `?` in your function.
#[derive(Debug)]
pub enum EventError {
    /// The event could not be handled, and trying again would not help. It is not
    /// delivered again.
    Failed {
        /// Written to the function's log alongside the failure.
        note: Option<String>,
    },
    /// The event could not be handled this time. It is delivered again until the
    /// function's attempt limit, then treated as failed. A best-effort function is
    /// never retried.
    Retry {
        /// Written to the function's log alongside the failure.
        note: Option<String>,
        /// The shortest wait before the next attempt. The host may wait longer.
        delay: Option<Duration>,
    },
}

impl<E: std::fmt::Display> From<E> for EventError {
    fn from(error: E) -> Self {
        EventError::Failed {
            note: Some(error.to_string()),
        }
    }
}

impl From<EventError> for types::EventError {
    fn from(error: EventError) -> Self {
        match error {
            EventError::Failed { note } => types::EventError::Failed(note),
            EventError::Retry { note, delay } => types::EventError::Retry(types::RetryRequest {
                note,
                delay_ms: delay.map(|delay| u32::try_from(delay.as_millis()).unwrap_or(u32::MAX)),
            }),
        }
    }
}
