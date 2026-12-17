use crate::IntoWebResponse;
use crate::wit::momento::web_function::response::{
    self as wit_response, Responder as WitResponder,
};
use crate::wit::momento::web_function::types::Header;
use momento_functions_bytes::Data;
use momento_functions_bytes::encoding::Encode;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

/// A WebError represents an error result produced by a function execution.
/// Functionally, it is also just an HTTP response - however, this allows for writing
/// functions with a return signature of `WebResult` if you are okay with all errors
/// being converted to 500s and returned in the body.
#[derive(Debug)]
pub struct WebError {
    source: Option<Box<dyn Error + Send + Sync>>,
    response: WebResponse,
}

impl WebError {
    pub fn message(message: impl Into<String>) -> Self {
        let message = message.into();
        let response = WebResponse {
            status: 500,
            headers: vec![],
            body: message.as_bytes().to_vec().into(),
        };
        Self {
            source: None,
            response,
        }
    }
}

impl<E: Error + Send + Sync + 'static> From<E> for WebError {
    fn from(e: E) -> Self {
        let body = format!("An error occurred during function invocation: {e:?}");
        Self {
            source: Some(Box::new(e)),
            response: WebResponse {
                status: 500,
                headers: vec![],
                body: body.into_bytes().into(),
            },
        }
    }
}

impl Display for WebError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "WebError(Source: {:?})", self.source)
    }
}

/// A Result type for implementing functions. Allows you to use `?` within your function body
/// to return a 500 with the error details.
pub type WebResult<T> = Result<T, WebError>;

impl<R> IntoWebResponse for Result<R, WebError>
where
    R: IntoWebResponse,
{
    fn response(self) -> WebResponse {
        match self {
            Ok(r) => r.response(),
            Err(e) => e.response,
        }
    }
}

impl IntoWebResponse for WebResponse {
    fn response(self) -> WebResponse {
        self
    }
}

/// This represents a response from a web function.
/// When constructed, it's a 200 response with no headers or body.
/// You can set the status, headers, and body via [WebResponse::with_status], [WebResponse::with_headers],
/// and [WebResponse::with_body] respectfully.
#[derive(Debug)]
pub struct WebResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Data,
}

impl Default for WebResponse {
    fn default() -> Self {
        Self {
            status: 200,
            headers: vec![],
            body: vec![].into(),
        }
    }
}

impl WebResponse {
    /// Creates a new default response.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the response status.
    pub fn with_status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }

    /// Adds a header to the response.
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    /// Overrides the collection of headers for the response.
    pub fn with_headers(mut self, headers: Vec<(String, String)>) -> Self {
        self.headers = headers;
        self
    }

    /// Sets the response body. If encoding the body fails, returns an error.
    pub fn with_body<E: Encode>(mut self, body: E) -> Result<Self, E::Error> {
        let body = body.try_serialize()?;
        self.body = body;
        Ok(self)
    }

    /// A response with a content type and a body that is already encoded.
    pub(crate) fn with_content(status: u16, content_type: &str, body: impl Into<Data>) -> Self {
        Self {
            status,
            headers: vec![("content-type".to_string(), content_type.to_string())],
            body: body.into(),
        }
    }

    pub(crate) fn send(self, responder: WitResponder) -> Result<(), wit_response::ResponseError> {
        WitResponder::send(
            responder,
            self.status,
            &headers_to_wit(self.headers),
            self.body.into(),
        )
    }
}

pub(crate) fn headers_to_wit(headers: Vec<(String, String)>) -> Vec<Header> {
    headers
        .into_iter()
        .map(|(name, value)| Header { name, value })
        .collect()
}

/// An error while replying to a request.
#[derive(Debug, thiserror::Error)]
pub enum ResponseError {
    /// The client stopped listening. Nothing more will be delivered.
    #[error("the client disconnected")]
    Disconnected,
    /// This invocation can't stream. Use [`crate::Responder::send`] instead.
    #[error("this invocation can't stream a response")]
    StreamingUnsupported,
    /// The host rejected the input. The message names the field and why.
    #[error("invalid response: {0}")]
    Invalid(String),
    /// A frame exceeded the per-frame byte limit.
    #[error("a frame exceeded the limit of {0} bytes")]
    TooLarge(u32),
    /// A buffer body failed partway through.
    #[error("the response body failed: {0}")]
    Source(std::io::Error),
}

impl From<wit_response::ResponseError> for ResponseError {
    fn from(error: wit_response::ResponseError) -> Self {
        match error {
            wit_response::ResponseError::Disconnected => Self::Disconnected,
            wit_response::ResponseError::StreamingUnsupported => Self::StreamingUnsupported,
            wit_response::ResponseError::Invalid(message) => Self::Invalid(message),
            wit_response::ResponseError::TooLarge(limit) => Self::TooLarge(limit),
            wit_response::ResponseError::Source(error) => Self::Source(error.into()),
        }
    }
}

const _: fn() = || {
    fn assert<T: Send + Sync + 'static>() {}
    assert::<WebError>();
    assert::<ResponseError>();
};
