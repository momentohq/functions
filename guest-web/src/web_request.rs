use momento_functions_bytes::{Data, Fields, encoding::Extract};

use crate::{IntoWebResponse, Method, WebResponse, wit::momento::web_function::types};

/// The request that invoked a web function: its body, plus everything else the
/// caller sent.
///
/// Accept this instead of a bare body when your function needs the method, path,
/// headers, query parameters or token metadata:
///
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_web::{WebRequest, invoke};
///
/// invoke!(describe);
/// fn describe(request: WebRequest<Data>) -> String {
///     format!("{} {}", request.method(), request.path())
/// }
/// ```
///
/// The body may be any type for which [Extract] is implemented.
#[derive(Debug)]
pub struct WebRequest<TBody> {
    invocation_id: String,
    method: Method,
    path: String,
    headers: Fields,
    query: Fields,
    token_metadata: Option<String>,
    body: TBody,
}

impl<TBody> WebRequest<TBody> {
    /// The ID of this invocation. Useful for connecting a caller's request to your logs.
    pub fn invocation_id(&self) -> &str {
        &self.invocation_id
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    /// The path relative to the function. If your function is deployed at
    /// `https://gomomento.com/my-function`, and you call
    /// `https://gomomento.com/my-function/search/me`, this is `search/me`.
    /// It is empty when the function is called at its own URL.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The request headers. Names are matched case-insensitively.
    pub fn headers(&self) -> &Fields {
        &self.headers
    }

    /// The first value of the header `name`, if the caller sent it.
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers.get(name)
    }

    /// The query parameters. Names are matched exactly.
    pub fn query(&self) -> &Fields {
        &self.query
    }

    /// The first value of the query parameter `name`, if the caller sent it.
    pub fn query_parameter(&self, name: &str) -> Option<String> {
        self.query.get(name)
    }

    /// The metadata within the caller's token, if present.
    pub fn token_metadata(&self) -> Option<&str> {
        self.token_metadata.as_deref()
    }

    pub fn body(&self) -> &TBody {
        &self.body
    }

    pub fn into_body(self) -> TBody {
        self.body
    }
}

impl WebRequest<Data> {
    /// Answers 408 if the body did not finish arriving before the call's deadline,
    /// otherwise 400 with the error details.
    pub(crate) fn extract_body<TBody: Extract>(self) -> Result<WebRequest<TBody>, WebResponse> {
        let body = TBody::extract(self.body).map_err(|error| {
            if TBody::timed_out(&error) {
                "Timed out reading request body".response().with_status(408)
            } else {
                format!("Failed to parse request body: {error}")
                    .response()
                    .with_status(400)
            }
        })?;
        Ok(WebRequest {
            invocation_id: self.invocation_id,
            method: self.method,
            path: self.path,
            headers: self.headers,
            query: self.query,
            token_metadata: self.token_metadata,
            body,
        })
    }
}

impl From<types::Request> for WebRequest<Data> {
    fn from(request: types::Request) -> Self {
        Self {
            invocation_id: request.invocation_id,
            method: request.method.into(),
            path: request.path,
            headers: request.headers.into(),
            query: request.query.into(),
            token_metadata: request.token_metadata,
            body: request.body.into(),
        }
    }
}
