use std::time::Duration;

use crate::wit::momento::event_function::types;

/// How an event function reports that it did not handle its event.
#[derive(Debug)]
pub enum EventFailure {
    /// The event could not be handled, and trying again would not help. It is not
    /// delivered again.
    Failed {
        /// Recorded by the host alongside the failure.
        note: Option<String>,
    },
    /// The event could not be handled this time. It is delivered again until the
    /// function's attempt limit, then treated as failed. A best-effort function is
    /// never retried.
    Retry {
        /// Recorded by the host alongside the failure.
        note: Option<String>,
        /// The shortest wait before the next attempt. The host may wait longer.
        delay: Option<Duration>,
    },
}

impl From<EventFailure> for types::EventError {
    fn from(failure: EventFailure) -> Self {
        match failure {
            EventFailure::Failed { note } => types::EventError::Failed(note),
            EventFailure::Retry { note, delay } => types::EventError::Retry(types::RetryRequest {
                note,
                delay_ms: delay.map(|delay| u32::try_from(delay.as_millis()).unwrap_or(u32::MAX)),
            }),
        }
    }
}
