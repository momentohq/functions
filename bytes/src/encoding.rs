//! Encoding and decoding of byte array payloads

use std::convert::Infallible;

use crate::Data;

/// Required to be implemented by encode error types.
pub trait EncodeError: std::error::Error + Send + Sync + 'static {}

impl EncodeError for Infallible {}

impl EncodeError for serde_json::Error {}

/// A payload which can be converted to a vector of bytes
pub trait Encode {
    /// The error type returned when encoding fails.
    type Error: EncodeError;
    /// Convert the payload to a vector of bytes
    fn try_serialize(self) -> Result<Data, Self::Error>;
}

// A pass-through for IO convenience
impl Encode for Data {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(self)
    }
}
impl Encode for Vec<u8> {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(self.into())
    }
}
impl Encode for &[u8] {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(self.to_vec().into())
    }
}
impl Encode for String {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(self.into_bytes().into())
    }
}
impl Encode for &str {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(self.as_bytes().to_vec().into())
    }
}
impl Encode for Option<Vec<u8>> {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        match self {
            Some(v) => Ok(v.into()),
            None => Ok(Vec::new().into()),
        }
    }
}
impl Encode for () {
    type Error = Infallible;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        Ok(Vec::new().into())
    }
}
impl Encode for serde_json::Value {
    type Error = serde_json::Error;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        serde_json::to_vec(&self).map(Into::into)
    }
}

/// Required to be implemented by extract error types.
pub trait ExtractError: std::error::Error + Send + Sync + 'static {}

// Blanket implementation for any trivially suitable error type
impl<T> ExtractError for T where T: std::error::Error + Send + Sync + 'static {}

/// Payload extractor for encodings
pub trait Extract: Sized {
    /// The error type returned when extraction fails.
    type Error: ExtractError;
    /// Convert from a payload to a value
    fn extract(payload: Data) -> Result<Self, Self::Error>;
    /// Whether `error` means the payload did not finish arriving before the call's deadline.
    fn timed_out(_error: &Self::Error) -> bool {
        false
    }
}

impl Extract for Vec<u8> {
    type Error = std::io::Error;
    fn extract(payload: Data) -> Result<Self, Self::Error> {
        payload.try_into_bytes()
    }
    fn timed_out(error: &Self::Error) -> bool {
        error.kind() == std::io::ErrorKind::TimedOut
    }
}

/// Fails with [`std::io::ErrorKind::InvalidData`] if the payload is not valid UTF-8.
impl Extract for String {
    type Error = std::io::Error;
    fn extract(payload: Data) -> Result<Self, Self::Error> {
        String::from_utf8(payload.try_into_bytes()?)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }
    fn timed_out(error: &Self::Error) -> bool {
        error.kind() == std::io::ErrorKind::TimedOut
    }
}

impl Extract for Data {
    type Error = Infallible;

    fn extract(payload: Data) -> Result<Self, Self::Error> {
        Ok(payload)
    }
}

/// JSON encoding and decoding
pub struct Json<T>(pub T);
impl<T: serde::de::DeserializeOwned> Extract for Json<T> {
    type Error = serde_json::Error;
    fn extract(payload: Data) -> Result<Self, Self::Error> {
        let bytes = payload.try_into_bytes().map_err(serde_json::Error::io)?;
        Ok(Json(serde_json::from_slice(&bytes)?))
    }
    fn timed_out(error: &Self::Error) -> bool {
        error.io_error_kind() == Some(std::io::ErrorKind::TimedOut)
    }
}

impl<T: serde::Serialize> Encode for Json<T> {
    type Error = serde_json::Error;
    fn try_serialize(self) -> Result<Data, Self::Error> {
        serde_json::to_vec(&self.0).map(Into::into)
    }
}
