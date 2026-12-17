use momento_functions_bytes::{Data, encoding::Extract};

use crate::{EventFailure, wit::momento::event_function::types};

/// The event that triggered an event function: its payload, plus how it is being
/// delivered.
///
/// Accept this instead of a bare payload when your function needs to know which
/// event or which delivery attempt it is handling:
///
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::{Event, event};
///
/// event!(triggered);
/// fn triggered(event: Event<Data>) {
///     if 1 < event.attempt() {
///         // This event has been delivered before.
///     }
/// }
/// ```
///
/// The payload may be any type for which [Extract] is implemented.
#[derive(Debug)]
pub struct Event<TPayload> {
    event_id: String,
    invocation_id: String,
    attempt: u32,
    payload: TPayload,
}

impl<TPayload> Event<TPayload> {
    /// The ID of the event. It stays the same across delivery attempts, so you can
    /// use it to make your handling idempotent.
    pub fn event_id(&self) -> &str {
        &self.event_id
    }

    /// The ID of this invocation, which is unique to this delivery attempt.
    pub fn invocation_id(&self) -> &str {
        &self.invocation_id
    }

    /// Which delivery attempt this is. The first is 1.
    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    pub fn payload(&self) -> &TPayload {
        &self.payload
    }

    pub fn into_payload(self) -> TPayload {
        self.payload
    }
}

impl Event<Data> {
    pub(crate) fn extract_payload<TPayload: Extract>(
        self,
    ) -> Result<Event<TPayload>, EventFailure> {
        let payload = TPayload::extract(self.payload).map_err(|error| EventFailure::Failed {
            note: Some(format!("Failed to extract event payload: {error}")),
        })?;
        Ok(Event {
            event_id: self.event_id,
            invocation_id: self.invocation_id,
            attempt: self.attempt,
            payload,
        })
    }
}

impl From<types::Event> for Event<Data> {
    fn from(event: types::Event) -> Self {
        Self {
            event_id: event.event_id,
            invocation_id: event.invocation_id,
            attempt: event.attempt,
            payload: event.payload.into(),
        }
    }
}
