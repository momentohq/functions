use thiserror::Error;

use crate::wit::momento::http::http;

/// An error returned by an HTTP request.
#[derive(Debug, Error)]
pub enum HttpError {
    /// An internal error occurred within Momento.
    #[error("internal error")]
    InternalError,
    /// The request failed for a reason not covered by another variant.
    #[error("request failed: {0}")]
    RequestFailed(String),
    /// The destination resolved to an address the function is not allowed to reach.
    #[error("destination not allowed: {0}")]
    DestinationNotAllowed(String),
    /// The provided URL was not valid.
    #[error("invalid url '{url}': {error}")]
    InvalidUrl { url: String, error: String },
    /// A provided header name was not valid.
    #[error("invalid header name '{header}': {error}")]
    InvalidHeaderName { header: String, error: String },
    /// A provided header value was not valid.
    #[error("invalid header value '{value}': {error}")]
    InvalidHeaderValue { value: String, error: String },
    /// A streamed request body failed while it was being sent.
    #[error("request body failed: {0}")]
    Body(std::io::Error),
    /// Momento couldn't federate into the request's IAM role.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The request did not complete within the allotted time. Often transient.
    #[error("request timed out: {0}")]
    Timeout(String),
    /// The connection to the server was not established within the allotted
    /// time. Often transient.
    #[error("connect timed out: {0}")]
    ConnectTimeout(String),
    /// Failed to establish a connection to the server (DNS resolution or TCP
    /// connect failed). Often transient.
    #[error("connection failed: {0}")]
    ConnectionFailed(String),
    /// The connection was established but dropped mid-request (e.g. connection
    /// reset by peer, broken pipe, unexpected EOF). Often transient.
    #[error("connection interrupted: {0}")]
    ConnectionInterrupted(String),
    /// The TLS handshake or certificate validation failed. Not retryable.
    #[error("tls error: {0}")]
    TlsError(String),
    /// The redirect limit was exceeded.
    #[error("too many redirects: {0}")]
    TooManyRedirects(String),
    /// A response was received but its body could not be decoded. Not retryable.
    #[error("malformed response: {0}")]
    MalformedResponse(String),
}

impl From<http::Error> for HttpError {
    fn from(error: http::Error) -> Self {
        match error {
            http::Error::InternalError => HttpError::InternalError,
            http::Error::RequestFailed(message) => HttpError::RequestFailed(message),
            http::Error::DestinationNotAllowed(message) => {
                HttpError::DestinationNotAllowed(message)
            }
            http::Error::InvalidUrl(invalid) => HttpError::InvalidUrl {
                url: invalid.url,
                error: invalid.error,
            },
            http::Error::InvalidHeaderName(invalid) => HttpError::InvalidHeaderName {
                header: invalid.header,
                error: invalid.error,
            },
            http::Error::InvalidHeaderValue(invalid) => HttpError::InvalidHeaderValue {
                value: invalid.value,
                error: invalid.error,
            },
            http::Error::Body(stream_error) => HttpError::Body(stream_error.into()),
            http::Error::Unauthorized(message) => HttpError::Unauthorized(message),
            http::Error::Timeout(message) => HttpError::Timeout(message),
            http::Error::ConnectTimeout(message) => HttpError::ConnectTimeout(message),
            http::Error::ConnectionFailed(message) => HttpError::ConnectionFailed(message),
            http::Error::ConnectionInterrupted(message) => {
                HttpError::ConnectionInterrupted(message)
            }
            http::Error::TlsError(message) => HttpError::TlsError(message),
            http::Error::TooManyRedirects(message) => HttpError::TooManyRedirects(message),
            http::Error::MalformedResponse(message) => HttpError::MalformedResponse(message),
        }
    }
}
