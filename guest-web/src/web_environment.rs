//! Information about the current invocation.

use std::{
    cell::{Cell, OnceCell},
    collections::HashMap,
    env,
};

use momento_functions_bytes::Fields;

use crate::wit::momento::web_function::types::Method;

// A function runs on one thread, in a fresh instance for every invocation, so the environment
// is set once and then leaked to hand out `&'static` references.
thread_local! {
    static ENVIRONMENT: Cell<Option<&'static WebEnvironment>> = const { Cell::new(None) };
}

/// Host-held name/value pairs, copied into a map only when first asked for.
#[derive(Default)]
struct LazyMap {
    fields: Option<Fields>,
    map: OnceCell<HashMap<String, String>>,
}

impl LazyMap {
    fn new(fields: Fields) -> Self {
        Self {
            fields: Some(fields),
            map: OnceCell::new(),
        }
    }

    fn get(&self) -> &HashMap<String, String> {
        self.map.get_or_init(|| {
            self.fields
                .as_ref()
                .map(Fields::to_string_map)
                .unwrap_or_default()
        })
    }
}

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
    headers: LazyMap,
    query_parameters: LazyMap,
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
        ENVIRONMENT.with(|current| {
            current.get().unwrap_or_else(|| {
                let environment: &'static WebEnvironment =
                    Box::leak(Box::new(WebEnvironment::default()));
                current.set(Some(environment));
                environment
            })
        })
    }

    pub(crate) fn set(
        invocation_id: String,
        http_method: String,
        http_path: String,
        token_metadata: Option<String>,
        headers: Fields,
        query: Fields,
    ) {
        let environment: &'static WebEnvironment = Box::leak(Box::new(WebEnvironment {
            function_name: env::var("__FUNCTION_NAME").unwrap_or_default(),
            invocation_id,
            headers: LazyMap::new(headers),
            query_parameters: LazyMap::new(query),
            token_metadata,
            http_method,
            http_path,
        }));
        ENVIRONMENT.with(|current| current.set(Some(environment)));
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
        self.headers.get()
    }

    /// A map of the query parameters used in the request when the function was invoked.
    /// If a name was repeated, the first value is kept.
    pub fn query_parameters(&self) -> &HashMap<String, String> {
        self.query_parameters.get()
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
