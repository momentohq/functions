use momento_functions_bytes::Data;

use crate::{
    IntoWebResponse, ResponseError,
    response::headers_to_wit,
    wit::momento::web_function::response::{
        BodyWriter as WitBodyWriter, Responder as WitResponder, SseWriter as WitSseWriter,
    },
};

/// Answers a request. Each method consumes it, so a request is answered at most once.
///
/// If a [`Responder`] is dropped without answering, the client receives a 500.
pub struct Responder {
    inner: WitResponder,
}

impl Responder {
    /// Send a complete response. A body that is [`Data`] still on the host streams through
    /// as it arrives.
    pub fn send(self, response: impl IntoWebResponse) -> Result<(), ResponseError> {
        Ok(response.response().send(self.inner)?)
    }

    /// Commit the status and headers, then write the body in pieces.
    pub fn send_stream(
        self,
        status: u16,
        headers: Vec<(String, String)>,
    ) -> Result<BodyWriter, ResponseError> {
        let inner = WitResponder::send_stream(self.inner, status, &headers_to_wit(headers))?;
        Ok(BodyWriter { inner })
    }

    /// Start a server-sent events response: `text/event-stream`, no-cache, keep-alive.
    pub fn sse(self) -> Result<SseWriter, ResponseError> {
        let inner = WitResponder::sse(self.inner)?;
        Ok(SseWriter { inner })
    }
}

impl From<WitResponder> for Responder {
    fn from(inner: WitResponder) -> Self {
        Self { inner }
    }
}

/// Writes a streaming response body.
///
/// Dropping a [`BodyWriter`] without calling [`finish`](BodyWriter::finish) aborts the
/// response, so the client sees a truncated body as an error rather than a complete one.
pub struct BodyWriter {
    inner: WitBodyWriter,
}

impl BodyWriter {
    /// Write a piece of the body. [`Data`] still on the host streams through as it arrives.
    pub fn write(&mut self, data: impl Into<Data>) -> Result<(), ResponseError> {
        Ok(self.inner.write(data.into().into())?)
    }

    /// End the body cleanly.
    pub fn finish(self) -> Result<(), ResponseError> {
        Ok(WitBodyWriter::finish(self.inner)?)
    }
}

/// Writes a server-sent events stream.
///
/// Dropping an [`SseWriter`] without calling [`close`](SseWriter::close) or
/// [`fail`](SseWriter::fail) behaves like `fail(500, ...)`.
pub struct SseWriter {
    inner: WitSseWriter,
}

impl SseWriter {
    /// Send an event, formatted according to the [SSE specification](https://html.spec.whatwg.org/multipage/server-sent-events.html).
    pub fn send(&mut self, event: SseEvent) -> Result<(), ResponseError> {
        let SseEvent {
            event,
            event_id,
            data,
        } = event;
        Ok(self
            .inner
            .send(event.as_deref(), event_id.as_deref(), data.map(Into::into))?)
    }

    /// Emit a final `http-error` event (`HTTP <status>: <message>`) and close the stream.
    pub fn fail(self, status: u16, message: impl AsRef<str>) {
        WitSseWriter::fail(self.inner, status, message.as_ref());
    }

    /// End the stream cleanly.
    pub fn close(self) -> Result<(), ResponseError> {
        Ok(WitSseWriter::close(self.inner)?)
    }
}

/// An SSE event to be sent to the client, formatted according to the SSE specification: <https://html.spec.whatwg.org/multipage/server-sent-events.html>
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

    /// Create a new SSE event with an event ID.
    ///
    /// The host requires at least one of an event type or data, so sending this alone fails with
    /// [`ResponseError::Invalid`]. Add one with [`SseEvent::with_event`] or [`SseEvent::with_data`].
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
}
