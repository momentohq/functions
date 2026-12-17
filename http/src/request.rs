use std::time::Duration;

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Json},
};

use crate::wit::momento::http::http;

/// An HTTP method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Delete,
    Patch,
    Options,
    Connect,
    Trace,
    /// Any other method, as sent.
    Other(String),
}

impl From<&str> for Method {
    fn from(method: &str) -> Self {
        match method.to_ascii_uppercase().as_str() {
            "GET" => Self::Get,
            "HEAD" => Self::Head,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "DELETE" => Self::Delete,
            "PATCH" => Self::Patch,
            "OPTIONS" => Self::Options,
            "CONNECT" => Self::Connect,
            "TRACE" => Self::Trace,
            _ => Self::Other(method.to_string()),
        }
    }
}

impl From<String> for Method {
    fn from(method: String) -> Self {
        Self::from(method.as_str())
    }
}

impl From<Method> for http::Method {
    fn from(method: Method) -> Self {
        match method {
            Method::Get => http::Method::Get,
            Method::Head => http::Method::Head,
            Method::Post => http::Method::Post,
            Method::Put => http::Method::Put,
            Method::Delete => http::Method::Delete,
            Method::Patch => http::Method::Patch,
            Method::Options => http::Method::Options,
            Method::Connect => http::Method::Connect,
            Method::Trace => http::Method::Trace,
            Method::Other(other) => http::Method::Other(other),
        }
    }
}

/// An IAM role for Momento to federate into when making the request.
pub struct IamRole {
    /// The ARN of the IAM role.
    pub role_arn: String,
    /// The AWS service name.
    pub service: String,
}

impl From<IamRole> for http::IamRole {
    fn from(r: IamRole) -> Self {
        http::IamRole {
            role_arn: r.role_arn,
            service: r.service,
        }
    }
}

/// Authorization strategy for an HTTP request.
pub enum Authorization {
    /// No special authorization. You can still include an `Authorization` header manually.
    None,
    /// Federate into an IAM role for the request.
    Federated(IamRole),
}

impl From<Authorization> for http::Authorization {
    fn from(a: Authorization) -> Self {
        match a {
            Authorization::None => http::Authorization::None,
            Authorization::Federated(r) => http::Authorization::Federated(r.into()),
        }
    }
}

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
    /// use momento_functions_http::Request;
    ///
    /// let request = Request::new("https://example.com/api", "GET");
    /// ```
    pub fn new(url: impl Into<String>, method: impl Into<Method>) -> Self {
        Self {
            url: url.into(),
            method: method.into(),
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
    /// use momento_functions_http::Request;
    ///
    /// let request = Request::new("https://example.com/api", "POST")
    ///     .with_headers([
    ///         ("Content-Type", "application/json"),
    ///         ("Accept", "application/json"),
    ///     ]);
    /// ```
    pub fn with_headers<K, V>(mut self, headers: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        self.headers
            .extend(headers.into_iter().map(|(k, v)| (k.into(), v.into())));
        self
    }

    /// Set the request body to a JSON-serialized value, and set the
    /// `content-type` header to `application/json`.
    ///
    /// # Examples
    /// ________
    /// ```rust,no_run
    /// use momento_functions_http::Request;
    /// use momento_functions_bytes::encoding::Json;
    ///
    /// #[derive(serde::Serialize)]
    /// struct Payload { message: String }
    ///
    /// let request = match Request::new("https://example.com/api", "POST")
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
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        {
            entry.1 = "application/json".to_string();
        } else {
            self.headers
                .push(("content-type".to_string(), "application/json".to_string()));
        }
        Ok(self)
    }

    /// Set the request body.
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
    /// use momento_functions_http::Request;
    ///
    /// let request = Request::new("https://example.com/api", "GET")
    ///     .with_request_timeout(Duration::from_secs(5));
    /// ```
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = Some(timeout);
        self
    }
}

impl From<Request> for http::Request {
    fn from(r: Request) -> Self {
        http::Request {
            url: r.url,
            method: r.method.into(),
            headers: r
                .headers
                .into_iter()
                .map(|(name, value)| http::Header { name, value })
                .collect(),
            body: r.body.into(),
            authorization: r.authorization.into(),
            // Saturate rather than wrap: a duration beyond u64::MAX ms is still an
            // effectively-unbounded timeout, so clamping to the max is the safe read.
            timeout_milliseconds: r
                .request_timeout
                .map(|timeout| u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX)),
        }
    }
}
