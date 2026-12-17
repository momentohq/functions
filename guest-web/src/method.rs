use crate::wit::momento::web_function::types;

/// The HTTP method of the request that invoked the function.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Any method without a variant of its own, as the client sent it.
    Other(String),
}

impl Method {
    /// The method as it appears on the request line: "GET", "POST", etc.
    pub fn as_str(&self) -> &str {
        match self {
            Method::Get => "GET",
            Method::Head => "HEAD",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
            Method::Options => "OPTIONS",
            Method::Connect => "CONNECT",
            Method::Trace => "TRACE",
            Method::Other(method) => method,
        }
    }
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<types::Method> for Method {
    fn from(method: types::Method) -> Self {
        match method {
            types::Method::Get => Method::Get,
            types::Method::Head => Method::Head,
            types::Method::Post => Method::Post,
            types::Method::Put => Method::Put,
            types::Method::Delete => Method::Delete,
            types::Method::Patch => Method::Patch,
            types::Method::Options => Method::Options,
            types::Method::Connect => Method::Connect,
            types::Method::Trace => Method::Trace,
            types::Method::Other(method) => Method::Other(method),
        }
    }
}
