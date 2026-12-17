use momento_functions_bytes::Data;

/// An SSE event to be sent to the client, formatted according to the SSE specification: https://html.spec.whatwg.org/multipage/server-sent-events.html
pub struct SseEvent {
    event: Option<String>,
    event_id: Option<String>,
    data: Option<Data>,
}

impl SseEvent {
    /// Create a new SSE event with an event type
    pub fn from_event(event: impl Into<String>) -> Self {
        Self {
            event: Some(event.into()),
            event_id: None,
            data: None,
        }
    }

    /// Create a new SSE event with an event ID
    pub fn from_event_id(event: impl Into<String>) -> Self {
        Self {
            event: None,
            event_id: Some(event.into()),
            data: None,
        }
    }

    /// Create a new SSE event with data.
    pub fn from_data(data: impl Into<Data>) -> Self {
        Self {
            event: None,
            event_id: None,
            data: Some(data.into()),
        }
    }

    /// Set the event type of this SSE event.
    pub fn with_event(mut self, event: impl Into<String>) -> Self {
        self.event = Some(event.into());
        self
    }

    /// Set the event ID of this SSE event.
    pub fn with_event_id(mut self, event_id: impl Into<String>) -> Self {
        self.event_id = Some(event_id.into());
        self
    }

    /// Set the data of this SSE event.
    pub fn with_data(mut self, data: impl Into<Data>) -> Self {
        self.data = Some(data.into());
        self
    }

    pub(crate) fn into_parts(self) -> (Option<String>, Option<String>, Option<Data>) {
        (self.event, self.event_id, self.data)
    }
}
