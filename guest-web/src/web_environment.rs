//! Information about the current invocation.

use std::{collections::HashMap, env, sync::OnceLock};

use crate::wit::momento::web_function::types::{Method, Request};

static ENVIRONMENT: OnceLock<WebEnvironment> = OnceLock::new();

/// Data structure containing easy-to-access information regarding the current invocation's
/// environment. Momento populates this from the request when your function starts, and from
/// environment variables normally accessible via `std::env::var()`.
/// ```rust,no_run
/// use momento_functions_guest_web::WebEnvironment;
/// let env = WebEnvironment::load();
///
/// let function_name = env.function_name();
/// let invocation_id = env.invocation_id();
/// ```
#[derive(Default)]
pub struct WebEnvironment {
    function_name: String,
    invocation_id: String,
    headers: HashMap<String, String>,
    query_parameters: HashMap<String, String>,
    token_metadata: Option<String>,
    http_method: String,
    http_path: String,
}

impl WebEnvironment {
    /// Returns the environment of the current invocation. This is safe to call multiple times.
    ///
    /// Every field is empty if the invocation was not started through [`crate::invoke!`] or
    /// [`crate::web_handler!`].
    pub fn load() -> &'static WebEnvironment {
        ENVIRONMENT.get_or_init(WebEnvironment::default)
    }

    pub(crate) fn set_from(request: &Request) {
        let environment = WebEnvironment {
            function_name: env::var("__FUNCTION_NAME").unwrap_or_default(),
            invocation_id: request.invocation_id.clone(),
            headers: string_map(request.headers.entries()),
            query_parameters: string_map(request.query.entries()),
            token_metadata: request.token_metadata.clone(),
            http_method: method_name(&request.method),
            http_path: request.path.clone(),
        };
        // Each invocation gets a fresh instance, so this is only ever set once.
        let _ = ENVIRONMENT.set(environment);
    }

    /// The name of the function. You can also access this via:
    /// ```rust,no_run
    /// let function_name = std::env::var("__FUNCTION_NAME").unwrap_or_default();
    /// ```
    pub fn function_name(&self) -> &String {
        &self.function_name
    }

    /// The ID of the currently executing invocation.
    pub fn invocation_id(&self) -> &String {
        &self.invocation_id
    }

    /// A map of the headers used in the request when the function was invoked.
    /// Header names are lowercase; if a name was repeated, the first value is kept.
    pub fn headers(&self) -> &HashMap<String, String> {
        &self.headers
    }

    /// A map of the query parameters used in the request when the function was invoked.
    /// If a name was repeated, the first value is kept.
    pub fn query_parameters(&self) -> &HashMap<String, String> {
        &self.query_parameters
    }

    /// The metadata within the caller's token, if present.
    pub fn token_metadata(&self) -> &Option<String> {
        &self.token_metadata
    }

    /// The HTTP method used in the request when the function was invoked.
    /// "GET", "POST", etc.
    pub fn http_method(&self) -> &str {
        &self.http_method
    }

    /// The HTTP path used in the request when the function was invoked.
    ///
    /// This is the path relative to the function's base URL: a call to
    /// `/my-function/search/me` gives `search/me`, and the base URL gives an empty string.
    pub fn http_path(&self) -> &str {
        &self.http_path
    }
}

pub(crate) fn method_name(method: &Method) -> String {
    match method {
        Method::Get => "GET".to_string(),
        Method::Head => "HEAD".to_string(),
        Method::Post => "POST".to_string(),
        Method::Put => "PUT".to_string(),
        Method::Delete => "DELETE".to_string(),
        Method::Patch => "PATCH".to_string(),
        Method::Options => "OPTIONS".to_string(),
        Method::Connect => "CONNECT".to_string(),
        Method::Trace => "TRACE".to_string(),
        Method::Other(other) => other.clone(),
    }
}

fn string_map(entries: Vec<(String, Vec<u8>)>) -> HashMap<String, String> {
    let mut map = HashMap::with_capacity(entries.len());
    for (name, value) in entries {
        map.entry(name)
            .or_insert_with(|| String::from_utf8_lossy(&value).into_owned());
    }
    map
}
