use crate::wit::momento::event::event;

/// The limit that refused an event.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TriggerLimit {
    /// The function is already running as many invocations at once as it is allowed.
    #[error("the function is at its concurrency limit")]
    Concurrency,
    /// The payload is larger than an event may carry. Carries the limit in bytes.
    #[error("the payload exceeds the limit of {0} bytes")]
    PayloadSize(u64),
    /// Events are being triggered faster than your account allows.
    #[error("events are being triggered too quickly")]
    Rate,
    /// The function has too many events waiting to be delivered.
    #[error("the function's backlog is full")]
    Backlog,
}

impl From<event::Limit> for TriggerLimit {
    fn from(limit: event::Limit) -> Self {
        match limit {
            event::Limit::Concurrency => TriggerLimit::Concurrency,
            event::Limit::PayloadSize(limit) => TriggerLimit::PayloadSize(limit),
            event::Limit::Rate => TriggerLimit::Rate,
            event::Limit::Backlog => TriggerLimit::Backlog,
        }
    }
}
