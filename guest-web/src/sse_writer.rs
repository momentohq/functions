use crate::{ResponseError, SseEvent, wit::momento::web_function::response};

/// A stream of server-sent events. Get one from [crate::Responder::sse].
///
/// Call [SseWriter::close] when the stream is complete. If the writer is dropped
/// without [SseWriter::close] or [SseWriter::fail], the stream ends as if you had
/// called `fail` with a 500.
pub struct SseWriter {
    resource: response::SseWriter,
}

impl SseWriter {
    /// Send an event to the caller, formatted according to the
    /// [SSE specification](https://html.spec.whatwg.org/multipage/server-sent-events.html).
    ///
    /// An event needs an event type or data. The event type and ID must not contain
    /// `\n`, `\r` or NUL and are limited to 512 bytes each. Data must be UTF-8 and is
    /// limited to 1MiB; newlines in it become multiple `data:` lines of one event.
    pub fn send(&mut self, event: SseEvent) -> Result<(), ResponseError> {
        let (event, event_id, data) = event.into_parts();
        Ok(self
            .resource
            .send(event.as_deref(), event_id.as_deref(), data.map(Into::into))?)
    }

    /// End the stream with a final `http-error` event, whose data is
    /// `HTTP <status>: <message>`.
    pub fn fail(self, status: u16, message: impl AsRef<str>) {
        response::SseWriter::fail(self.resource, status, message.as_ref())
    }

    /// End the stream cleanly.
    pub fn close(self) -> Result<(), ResponseError> {
        Ok(response::SseWriter::close(self.resource)?)
    }
}

impl From<response::SseWriter> for SseWriter {
    fn from(resource: response::SseWriter) -> Self {
        Self { resource }
    }
}
