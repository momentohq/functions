use std::time::Duration;

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Json},
};

use crate::{Authorization, Method, wit::momento::http::http};

/// An HTTP request.
///
/// Construct with [`Request::new`] and configure using the builder methods.
pub struct Request {
    url: String,
    method: Method,
    headers: Vec<(String, String)>,
    body: Data,
    authorization: Authorization,
    request_timeout: Option<Duration>,
}

impl Request {
    /// Create a new request with no body and no authorization.
    ///
    /// # Examples
    /// ________
    /// Build a GET request:
    /// ```rust,no_run
    /// use momento_functions_http::{Method, Request};
    ///
    /// let request = Request::new("https://example.com/api", Method::Get);
    /// ```
    pub fn new(url: impl Into<String>, method: Method) -> Self {
        Self {
            url: url.into(),
            method,
            headers: Vec::new(),
            body: Data::from(vec![]),
            authorization: Authorization::None,
            request_timeout: None,
        }
    }

    /// Add a header to the request.
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Add multiple headers to the request at once.
    ///
    /// # Examples
    /// ________
    /// ```rust,no_run
    /// use momento_functions_http::{Method, Request};
    ///
    /// let request = Request::new("https://example.com/api", Method::Post)
    ///     .with_headers([
    ///         ("Content-Type", "application/json"),
    ///         ("Accept", "application/json"),
    ///     ]);
    /// ```
    pub fn with_headers<TName, TValue>(
        mut self,
        headers: impl IntoIterator<Item = (TName, TValue)>,
    ) -> Self
    where
        TName: Into<String>,
        TValue: Into<String>,
    {
        self.headers.extend(
            headers
                .into_iter()
                .map(|(name, value)| (name.into(), value.into())),
        );
        self
    }

    /// Set the request body to a JSON-serialized value, and set the
    /// `content-type` header to `application/json`.
    ///
    /// # Examples
    /// ________
    /// ```rust,no_run
    /// use momento_functions_bytes::encoding::Json;
    /// use momento_functions_http::{Method, Request};
    ///
    /// #[derive(serde::Serialize)]
    /// struct Payload { message: String }
    ///
    /// let request = match Request::new("https://example.com/api", Method::Post)
    ///     .json(Json(Payload { message: "hello".to_string() }))
    /// {
    ///     Ok(request) => request,
    ///     Err(e) => {
    ///         eprintln!("failed to serialize body: {e}");
    ///         return;
    ///     }
    /// };
    /// ```
    pub fn json<T: serde::Serialize>(mut self, body: Json<T>) -> Result<Self, serde_json::Error> {
        self.body = body.try_serialize()?;
        if let Some(entry) = self
            .headers
            .iter_mut()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        {
            entry.1 = "application/json".to_string();
        } else {
            self.headers
                .push(("content-type".to_string(), "application/json".to_string()));
        }
        Ok(self)
    }

    /// Set the request body. A body read from the host, such as the body of the
    /// request that invoked your function, streams to the server as it arrives.
    pub fn with_body(mut self, body: impl Into<Data>) -> Self {
        self.body = body.into();
        self
    }

    /// Set the authorization strategy.
    pub fn with_authorization(mut self, authorization: Authorization) -> Self {
        self.authorization = authorization;
        self
    }

    /// Set a total timeout for the request. If the whole request — connecting,
    /// sending, and receiving the full response — does not complete within this
    /// duration, it fails with a timeout error. The duration is converted to
    /// whole milliseconds when handed to the host.
    ///
    /// # Examples
    /// ________
    /// ```rust,no_run
    /// use std::time::Duration;
    /// use momento_functions_http::{Method, Request};
    ///
    /// let request = Request::new("https://example.com/api", Method::Get)
    ///     .with_request_timeout(Duration::from_secs(5));
    /// ```
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = Some(timeout);
        self
    }
}

impl From<Request> for http::Request {
    fn from(request: Request) -> Self {
        http::Request {
            url: request.url,
            method: request.method.into(),
            headers: request
                .headers
                .into_iter()
                .map(|(name, value)| http::Header { name, value })
                .collect(),
            body: request.body.into(),
            authorization: request.authorization.into(),
            // A duration past u64::MAX milliseconds is effectively unbounded.
            timeout_milliseconds: request
                .request_timeout
                .map(|timeout| u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX)),
        }
    }
}
