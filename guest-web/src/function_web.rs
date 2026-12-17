use crate::web_environment::method_name;
use crate::wit::momento::web_function::{response::Responder as WitResponder, types::Request};
use crate::{IntoWebResponse, ResponseError, WebEnvironment, WebRequest, WebResponse};
use momento_functions_bytes::{Data, encoding::Extract};

/// Create a handler that accepts a post payload and returns a response.
///
/// You can accept the request body as [momento_functions_bytes::Data], or as any type for which
/// [Extract] is implemented, such as `Vec<u8>`, `String`, or
/// [momento_functions_bytes::encoding::Json].
///
/// The request body may still be arriving when your function starts. Accepting `Data` lets you
/// read it through `std::io::Read` as it arrives. Any other type waits for the whole body first.
///
/// If the body cannot be extracted into your input type, this automatically returns an error
/// response: 408 if the body did not finish arriving before the call's deadline, otherwise 400
/// with the error details. If you would rather handle these errors yourself, accept `Data` and
/// read or extract it yourself.
///
/// Your implementation function must return a value which implements the [IntoWebResponse] trait.
/// Implementations of this trait are provided for
/// - [crate::WebResponse]: A basic response representation and builder
/// - `WebResult<impl IntoWebResponse>`: Allows you to return results where errors will be converted
///   to 500 responses.
/// - [()]: Results in an empty 204.
/// - [String] and [&str]: Results in a 200 with the string body.
/// - `Vec<u8>` and `&[u8]`: Results in a 200 with the binary body.
/// - [momento_functions_bytes::encoding::Json]: Results in a 200 with the Json body, or a 500 if the Json could not be serialized.
///
/// You may also implement [IntoWebResponse] for your own types.
///
/// **Raw Bytes Input:**
/// ```rust
/// use std::error::Error;
///
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_web::{invoke, WebResponse};
///
/// invoke!(ping);
/// fn ping(payload: Data) -> &'static str {
///     "pong"
/// }
/// ```
///
/// **Typed JSON Input:**
/// ```rust
/// use std::error::Error;
///
/// use momento_functions_guest_web::{invoke, WebResponse};
/// use momento_functions_bytes::encoding::Json;
///
/// #[derive(serde::Deserialize)]
/// struct Request {
///     name: String,
/// }
/// #[derive(serde::Serialize)]
/// struct Response {
///     message: String,
/// }
///
/// invoke!(greet);
/// fn greet(Json(request): Json<Request>) -> Json<Response> {
///     Json(Response { message: format!("Hello, {}!", request.name) })
/// }
/// ```
#[macro_export]
macro_rules! invoke {
    ($post_handler: ident) => {
        struct WebFunction;
        $crate::wit::export_web_function!(WebFunction with_types_in $crate::wit);

        #[automatically_derived]
        impl $crate::wit::exports::momento::web_function::handler::Guest for WebFunction {
            fn handle(
                request: $crate::wit::momento::web_function::types::Request,
                responder: $crate::wit::momento::web_function::response::Responder,
            ) {
                $crate::invoke_template(request, responder, $post_handler)
            }
        }
    };
}

/// Create a handler that gets the whole request and decides how to answer it.
///
/// Use this instead of [`invoke!`] when you need the method, path, headers or query of the
/// request, or when you want to stream the response. Your handler receives a [`WebRequest`] and
/// the [`Responder`](crate::Responder); answer the request by consuming the responder.
///
/// ```rust
/// use momento_functions_guest_web::{Responder, WebRequest, web_handler};
///
/// web_handler!(handler);
/// fn handler(request: WebRequest, responder: Responder) {
///     let _ = responder.send(format!("You called {} {}", request.method, request.path));
/// }
/// ```
///
/// **Server-sent events:**
/// ```rust
/// use momento_functions_guest_web::{Responder, SseEvent, WebRequest, web_handler};
///
/// web_handler!(handler);
/// fn handler(_request: WebRequest, responder: Responder) {
///     let Ok(mut sse) = responder.sse() else { return };
///     for i in 0..3 {
///         if sse.send(SseEvent::from_data(format!("tick {i}"))).is_err() {
///             return;
///         }
///     }
///     let _ = sse.close();
/// }
/// ```
#[macro_export]
macro_rules! web_handler {
    ($handler: ident) => {
        struct WebFunction;
        $crate::wit::export_web_function!(WebFunction with_types_in $crate::wit);

        #[automatically_derived]
        impl $crate::wit::exports::momento::web_function::handler::Guest for WebFunction {
            fn handle(
                request: $crate::wit::momento::web_function::types::Request,
                responder: $crate::wit::momento::web_function::response::Responder,
            ) {
                $crate::web_handler_template(request, responder, $handler)
            }
        }
    };
}

/// An internal helper for the invoke! macro.
#[doc(hidden)]
pub fn invoke_template<TExtract, TResponse>(
    request: Request,
    responder: WitResponder,
    handler: fn(request: TExtract) -> TResponse,
) where
    TExtract: Extract,
    TResponse: IntoWebResponse,
{
    let Request {
        invocation_id,
        method,
        path,
        headers,
        query,
        token_metadata,
        body,
    } = request;
    WebEnvironment::set(
        invocation_id,
        method_name(&method),
        path,
        token_metadata,
        headers.into(),
        query.into(),
    );
    let response = match TExtract::extract(Data::from(body)) {
        Ok(input) => handler(input).response(),
        Err(error) => {
            let (status, message) = if TExtract::timed_out(&error) {
                (408, "Timed out reading request body".to_string())
            } else {
                (400, format!("Failed to parse request body: {error}"))
            };
            WebResponse::with_content(status, "text/plain; charset=utf-8", message)
        }
    };
    report_send_failure(response.send(responder));
}

/// An internal helper for the web_handler! macro.
#[doc(hidden)]
pub fn web_handler_template(
    request: Request,
    responder: WitResponder,
    handler: fn(WebRequest, crate::Responder),
) {
    let request = WebRequest::from(request);
    WebEnvironment::set(
        request.invocation_id.clone(),
        request.method.clone(),
        request.path.clone(),
        request.token_metadata.clone(),
        request.headers.clone(),
        request.query.clone(),
    );
    handler(request, responder.into());
}

fn report_send_failure(
    result: Result<(), crate::wit::momento::web_function::response::ResponseError>,
) {
    if let Err(error) = result {
        let error = ResponseError::from(error);
        // A client that went away is not worth a log line.
        if !matches!(error, ResponseError::Disconnected) {
            eprintln!("failed to send response: {error}");
        }
    }
}
