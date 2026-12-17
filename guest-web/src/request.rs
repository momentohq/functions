use momento_functions_bytes::{Data, Fields};

use crate::{web_environment::method_name, wit::momento::web_function::types::Request};

/// A request to a web function, for handlers written with [`crate::web_handler!`].
pub struct WebRequest {
    /// Unique to this invocation.
    pub invocation_id: String,
    /// "GET", "POST", etc.
    pub method: String,
    /// Relative to the function's base URL: `/my-function/foo/bar` gives `foo/bar`.
    /// Empty at the base URL.
    pub path: String,
    /// Header names are matched case-insensitively.
    pub headers: Fields,
    /// Query parameter names are matched exactly.
    pub query: Fields,
    /// The metadata within the caller's token, if present.
    pub token_metadata: Option<String>,
    /// The request body, which may still be arriving. Pass it unread to an outbound
    /// http call or [`crate::Responder::send`] and it streams through.
    pub body: Data,
}

impl From<Request> for WebRequest {
    fn from(request: Request) -> Self {
        Self {
            invocation_id: request.invocation_id,
            method: method_name(&request.method),
            path: request.path,
            headers: request.headers.into(),
            query: request.query.into(),
            token_metadata: request.token_metadata,
            body: request.body.into(),
        }
    }
}
