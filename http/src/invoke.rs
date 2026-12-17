use momento_functions_bytes::Data;
use thiserror::Error;

use crate::{request::Request, wit::momento::http::http};

/// An error returned by an HTTP request.
#[derive(Debug, Error)]
pub enum HttpError {
    /// An internal error occurred within Momento.
    #[error("internal error")]
    InternalError,
    /// The request failed for a reason not covered by another case.
    #[error("request failed: {0}")]
    RequestFailed(String),
    /// The destination resolved to an address outside the function's allowed CIDRs.
    #[error("destination not allowed: {0}")]
    DestinationNotAllowed(String),
    /// A buffer request body failed while it was being sent.
    #[error("request body failed: {0}")]
    Body(std::io::Error),
    /// Momento couldn't federate into the request's IAM role.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The provided URL was not valid.
    #[error("invalid url '{url}': {error}")]
    InvalidUrl { url: String, error: String },
    /// A provided header name was not valid.
    #[error("invalid header name '{header}': {error}")]
    InvalidHeaderName { header: String, error: String },
    /// A provided header value was not valid.
    #[error("invalid header value '{value}': {error}")]
    InvalidHeaderValue { value: String, error: String },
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
    fn from(e: http::Error) -> Self {
        match e {
            http::Error::InternalError => HttpError::InternalError,
            http::Error::RequestFailed(s) => HttpError::RequestFailed(s),
            http::Error::DestinationNotAllowed(s) => HttpError::DestinationNotAllowed(s),
            http::Error::Body(e) => HttpError::Body(e.into()),
            http::Error::Unauthorized(s) => HttpError::Unauthorized(s),
            http::Error::InvalidUrl(u) => HttpError::InvalidUrl {
                url: u.url,
                error: u.error,
            },
            http::Error::InvalidHeaderName(h) => HttpError::InvalidHeaderName {
                header: h.header,
                error: h.error,
            },
            http::Error::InvalidHeaderValue(v) => HttpError::InvalidHeaderValue {
                value: v.value,
                error: v.error,
            },
            http::Error::Timeout(s) => HttpError::Timeout(s),
            http::Error::ConnectTimeout(s) => HttpError::ConnectTimeout(s),
            http::Error::ConnectionFailed(s) => HttpError::ConnectionFailed(s),
            http::Error::ConnectionInterrupted(s) => HttpError::ConnectionInterrupted(s),
            http::Error::TlsError(s) => HttpError::TlsError(s),
            http::Error::TooManyRedirects(s) => HttpError::TooManyRedirects(s),
            http::Error::MalformedResponse(s) => HttpError::MalformedResponse(s),
        }
    }
}

/// A response from an HTTP request.
///
/// The `body` is exposed as [`Data`] so bytes are only read when you need them.
/// Call [`Data::into_bytes`] to fully materialize the body, or read it in
/// chunks via the underlying buffer resource.
pub struct Response {
    /// The HTTP status code.
    pub status: u16,
    /// Response headers as name-value pairs, with values converted lossily from UTF-8.
    pub headers: Vec<(String, String)>,
    /// The response body. Read on demand to avoid unnecessary allocation.
    pub body: Data,
}

impl From<http::Response> for Response {
    fn from(r: http::Response) -> Self {
        Response {
            status: r.status,
            headers: r
                .headers
                .entries()
                .into_iter()
                .map(|(name, value)| (name, String::from_utf8_lossy(&value).into_owned()))
                .collect(),
            body: Data::from(r.body),
        }
    }
}

/// Send an HTTP request.
///
/// # Arguments
/// * `request` - The request to send.
///
/// # Examples
/// ________
/// Send a GET request:
/// ```rust,no_run
/// use momento_functions_http::{invoke, Request};
///
/// match invoke(Request::new("https://example.com/api", "GET")) {
///     Ok(response) => println!("status: {}", response.status),
///     Err(e) => eprintln!("request failed: {e}"),
/// }
/// ```
///
/// Send a POST request with a JSON body:
/// ```rust,no_run
/// use momento_functions_http::{invoke, Request};
///
/// match invoke(
///     Request::new("https://example.com/api", "POST")
///         .with_header("Content-Type", "application/json")
///         .with_body(b"{\"key\": \"value\"}".to_vec()),
/// ) {
///     Ok(response) => println!("status: {}", response.status),
///     Err(e) => eprintln!("request failed: {e}"),
/// }
/// ```
pub fn invoke(request: Request) -> Result<Response, HttpError> {
    http::invoke(request.into())
        .map(Into::into)
        .map_err(Into::into)
}

const _: fn() = || {
    fn assert<T: Send + Sync + std::error::Error + 'static>() {}
    assert::<HttpError>();
};
