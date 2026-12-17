use crate::wit::momento::web_function::response;

/// Why the host could not deliver part of a response.
#[derive(Debug, thiserror::Error)]
pub enum ResponseError {
    /// The client stopped listening. Nothing more will be delivered.
    #[error("the client stopped listening")]
    Disconnected,
    /// This invocation cannot stream. Answer with [crate::Responder::send] instead.
    #[error("this invocation cannot stream a response")]
    StreamingUnsupported,
    /// The host rejected part of the response. The message names the field and why.
    #[error("invalid response: {0}")]
    Invalid(String),
    /// A frame was larger than the host accepts. Carries the limit in bytes.
    #[error("frame exceeds the limit of {0} bytes")]
    TooLarge(u32),
    /// A body held on the host failed partway through.
    #[error("response body failed partway through")]
    Source(#[source] std::io::Error),
}

impl From<response::ResponseError> for ResponseError {
    fn from(error: response::ResponseError) -> Self {
        match error {
            response::ResponseError::Disconnected => ResponseError::Disconnected,
            response::ResponseError::StreamingUnsupported => ResponseError::StreamingUnsupported,
            response::ResponseError::Invalid(message) => ResponseError::Invalid(message),
            response::ResponseError::TooLarge(limit) => ResponseError::TooLarge(limit),
            response::ResponseError::Source(error) => ResponseError::Source(error.into()),
        }
    }
}
