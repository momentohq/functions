use crate::{HttpError, Request, Response, wit::momento::http::http};

/// Send an HTTP request.
///
/// # Examples
/// ________
/// Send a GET request:
/// ```rust,no_run
/// use momento_functions_http::{Method, Request, invoke};
///
/// match invoke(Request::new("https://example.com/api", Method::Get)) {
///     Ok(response) => println!("status: {}", response.status),
///     Err(e) => eprintln!("request failed: {e}"),
/// }
/// ```
///
/// Send a POST request with a JSON body:
/// ```rust,no_run
/// use momento_functions_http::{Method, Request, invoke};
///
/// match invoke(
///     Request::new("https://example.com/api", Method::Post)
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
