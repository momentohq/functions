use momento_functions_bytes::{Data, Fields};

use crate::wit::momento::http::http;

/// A response from an HTTP request.
///
/// Headers and body stay on the host until you read them. Call
/// [`Data::into_bytes`] to read the whole body, or read it in chunks through
/// [`std::io::Read`].
pub struct Response {
    /// The HTTP status code.
    pub status: u16,
    /// Response headers. Names are matched case-insensitively.
    pub headers: Fields,
    /// The response body.
    pub body: Data,
}

impl From<http::Response> for Response {
    fn from(response: http::Response) -> Self {
        Response {
            status: response.status,
            headers: response.headers.into(),
            body: response.body.into(),
        }
    }
}
