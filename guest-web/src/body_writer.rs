use momento_functions_bytes::Data;

use crate::{ResponseError, wit::momento::web_function::response};

/// A response body you write a piece at a time. Get one from
/// [crate::Responder::stream].
///
/// Call [BodyWriter::finish] when the body is complete. If the writer is dropped
/// without it, the response is aborted, so the caller sees a truncated body as an
/// error rather than a complete one.
pub struct BodyWriter {
    resource: response::BodyWriter,
}

impl BodyWriter {
    /// Send a chunk of bytes to the caller as-is, without any framing. A
    /// [Data] held on the host streams through as it arrives.
    pub fn write(&mut self, chunk: impl Into<Data>) -> Result<(), ResponseError> {
        Ok(self.resource.write(chunk.into().into())?)
    }

    /// End the body cleanly.
    pub fn finish(self) -> Result<(), ResponseError> {
        Ok(response::BodyWriter::finish(self.resource)?)
    }
}

impl From<response::BodyWriter> for BodyWriter {
    fn from(resource: response::BodyWriter) -> Self {
        Self { resource }
    }
}
