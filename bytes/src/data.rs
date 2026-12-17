use crate::wit::momento::bytes::bytes::{Buffer, Data as WitData, StreamError};
use std::collections::VecDeque;

/// A buffer of bytes, which may be inline or on the host.
///
/// Some bulk data processing Functions may choose to pass data straight from a
/// request or response body to another request or response body. To improve
/// performance on these kinds of Functions, `Data` avoids copying the buffer
/// into your function's memory.
///
/// # Read
/// `Data` implements `std::io::Read`, so you can plug it into a fairly wide
/// variety of libraries that can consume data from a stream.
///
/// Note that when `read()` returns `Ok(0)`, that means the stream has ended.
#[derive(Debug)]
pub struct Data {
    data: Location,
}

impl Data {
    /// Turn the Data into a plain `Vec<u8>`.
    ///
    /// If the data is buffered on the host, this will read the buffer completely
    /// into your function's memory. You should use this with caution!
    ///
    /// For small buffers, this is inconsequential. For larger buffers, this may
    /// cause your function to run out of memory or to run slowly.
    ///
    /// If the host's source fails partway through, this returns the bytes that
    /// arrived before the failure. Use [`Data::try_into_bytes`] to see the failure
    /// instead.
    pub fn into_bytes(self) -> Vec<u8> {
        self.data.into_bytes()
    }

    /// Like [`Data::into_bytes`], but fails if the host's source fails partway
    /// through instead of returning the bytes that arrived before the failure.
    ///
    /// The error is [`std::io::ErrorKind::TimedOut`] if the call's deadline expired
    /// while the data was still arriving, [`std::io::ErrorKind::ConnectionAborted`] if
    /// the sender stopped before finishing, otherwise [`std::io::ErrorKind::Other`]
    /// carrying the host's message.
    pub fn try_into_bytes(self) -> std::io::Result<Vec<u8>> {
        self.data.try_into_bytes()
    }
}

impl std::io::Read for Data {
    /// Read bytes from the Data into the provided buffer, returning how many bytes were read.
    ///
    /// Always returns `Ok(0 < n)` while the stream is still open.
    /// Returns `Ok(0)` when the stream is done.
    /// Returns `Err` if the host's source failed partway through, after the bytes that arrived
    /// before the failure: [`std::io::ErrorKind::TimedOut`] if the call's deadline expired
    /// while the data was still arriving, [`std::io::ErrorKind::ConnectionAborted`] if the
    /// sender stopped before finishing, otherwise [`std::io::ErrorKind::Other`] carrying
    /// the host's message.
    #[allow(
        clippy::expect_used,
        reason = "The length is checked before popping from the buffer."
    )]
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match &mut self.data {
            Location::Inline { buffer } => {
                let bytes_to_read = std::cmp::min(buf.len(), buffer.len());
                for raw_byte in buf.iter_mut().take(bytes_to_read) {
                    *raw_byte = buffer.pop_front().expect("already checked length");
                }
                Ok(bytes_to_read)
            }
            Location::OnHost { resource } => match resource.read(buf.len() as u32)? {
                Some(chunk) => {
                    let bytes_read = chunk.len();
                    buf[..bytes_read].copy_from_slice(&chunk);
                    Ok(bytes_read)
                }
                None => Ok(0),
            },
        }
    }
}

impl From<StreamError> for std::io::Error {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::TimedOut => std::io::ErrorKind::TimedOut.into(),
            // `ErrorKind::Interrupted` would make `Read::read_to_end` retry forever,
            // because a failed buffer returns the same error on every call.
            StreamError::Interrupted => std::io::ErrorKind::ConnectionAborted.into(),
            StreamError::Failed(message) => std::io::Error::other(message),
        }
    }
}

impl From<WitData> for Data {
    fn from(value: WitData) -> Self {
        match value {
            WitData::Bytes(bytes) => Self {
                data: Location::Inline {
                    buffer: bytes.into(),
                },
            },
            WitData::Buffer(resource) => Self {
                data: Location::OnHost { resource },
            },
        }
    }
}

/// Host calls return bare buffers (valkey values, S3 bodies, HTTP bodies, ...).
impl From<Buffer> for Data {
    fn from(resource: Buffer) -> Self {
        Self {
            data: Location::OnHost { resource },
        }
    }
}

impl From<Vec<u8>> for Data {
    fn from(value: Vec<u8>) -> Self {
        Self {
            data: Location::Inline {
                buffer: value.into(),
            },
        }
    }
}

impl From<&[u8]> for Data {
    fn from(value: &[u8]) -> Self {
        Self {
            data: Location::Inline {
                buffer: value.to_vec().into(),
            },
        }
    }
}

impl From<String> for Data {
    fn from(value: String) -> Self {
        Self {
            data: Location::Inline {
                buffer: value.into_bytes().into(),
            },
        }
    }
}

impl From<&str> for Data {
    fn from(value: &str) -> Self {
        Self {
            data: Location::Inline {
                buffer: value.as_bytes().to_vec().into(),
            },
        }
    }
}

enum Location {
    Inline { buffer: VecDeque<u8> },
    OnHost { resource: Buffer },
}
impl Location {
    fn into_bytes(self) -> Vec<u8> {
        match self {
            Location::Inline { buffer } => buffer.into(),
            Location::OnHost { resource } => {
                let mut buffer = Vec::with_capacity(resource.available() as usize);
                // A failure ends the read; `try_into_bytes` is the variant that reports it.
                while let Ok(Some(chunk)) = resource.read(resource.available().max(16384)) {
                    buffer.extend(chunk);
                }
                buffer
            }
        }
    }

    fn try_into_bytes(self) -> std::io::Result<Vec<u8>> {
        match self {
            Location::Inline { buffer } => Ok(buffer.into()),
            Location::OnHost { resource } => {
                let mut buffer = Vec::with_capacity(resource.available() as usize);
                while let Some(chunk) = resource.read(resource.available().max(16384))? {
                    buffer.extend(chunk);
                }
                Ok(buffer)
            }
        }
    }
}

impl std::fmt::Debug for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Location::Inline { buffer } => f
                .debug_struct("Inline")
                .field("length", &buffer.len())
                .finish(),
            Location::OnHost { resource } => f
                .debug_struct("OnHost")
                .field("available", &resource.available())
                .finish(),
        }
    }
}

impl From<Data> for WitData {
    fn from(data: Data) -> Self {
        match data.data {
            Location::Inline { buffer } => Self::Bytes(buffer.into()),
            Location::OnHost { resource } => Self::Buffer(resource),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_stream_does_not_map_to_retryable_io_kind() {
        // `Read::read_to_end` loops on `ErrorKind::Interrupted`, and a failed buffer
        // keeps returning the same error.
        let error = std::io::Error::from(StreamError::Interrupted);
        assert_ne!(error.kind(), std::io::ErrorKind::Interrupted);
    }
}
