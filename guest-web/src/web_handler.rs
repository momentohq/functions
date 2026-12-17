use crate::{
    FromWebRequest, IntoWebResponse, Responder, StreamingOutcome,
    wit::momento::web_function::{response, types},
};

/// Create a handler for a Momento Web Function.
///
/// Your function accepts the request, and either returns the response or takes a
/// [Responder] to stream it.
///
/// # The request
///
/// Accept the request body as [momento_functions_bytes::Data], or as any type for which
/// [Extract](momento_functions_bytes::encoding::Extract) is implemented, such as `Vec<u8>`,
/// `String`, or [momento_functions_bytes::encoding::Json]. Wrap that type in
/// [WebRequest](crate::WebRequest) to also get the method, path, headers, query parameters
/// and token metadata.
///
/// The request body may still be arriving when your function starts. Accepting `Data` lets you
/// read it through `std::io::Read` as it arrives. Any other type waits for the whole body first.
///
/// If the body cannot be extracted into your input type, this automatically returns an error
/// response: 408 if the body did not finish arriving before the call's deadline, otherwise 400
/// with the error details. If you would rather handle these errors yourself, accept `Data` and
/// read or extract it yourself.
///
/// # The response
///
/// A function that returns its response must return a value which implements the
/// [IntoWebResponse] trait. Implementations of this trait are provided for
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
/// A function that takes a [Responder] as its second argument answers through it, and returns
/// `()` or `WebResult<()>`.
///
/// **Raw Bytes Input:**
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_web::invoke;
///
/// invoke!(ping);
/// fn ping(payload: Data) -> &'static str {
///     "pong"
/// }
/// ```
///
/// **Typed JSON Input:**
/// ```rust
/// use momento_functions_guest_web::invoke;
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
///
/// **Streamed Response:**
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_web::{Responder, WebRequest, WebResult, invoke};
///
/// invoke!(echo_in_pieces);
/// fn echo_in_pieces(request: WebRequest<Data>, responder: Responder) -> WebResult<()> {
///     let mut body = responder.stream(200, vec![])?;
///     body.write("you sent: ")?;
///     body.write(request.into_body())?;
///     body.finish()?;
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! invoke {
    ($handler: ident) => {
        struct WebFunction;
        momento_functions_guest_web::wit::export_web_function!(WebFunction);

        #[automatically_derived]
        impl momento_functions_guest_web::wit::exports::momento::web_function::handler::Guest for WebFunction {
            fn handle(
                request: momento_functions_guest_web::wit::exports::momento::web_function::handler::Request,
                responder: momento_functions_guest_web::wit::exports::momento::web_function::handler::Responder,
            ) {
                momento_functions_guest_web::WebHandler::handle($handler, request, responder)
            }
        }
    };
}

/// The function signatures the [invoke!] macro accepts.
///
/// `TSignature` only tells the signatures apart; you never name it.
pub trait WebHandler<TSignature> {
    #[doc(hidden)]
    fn handle(self, request: types::Request, responder: response::Responder);
}

impl<TFunction, TVia, TRequest, TResponse> WebHandler<(TVia, TRequest)> for TFunction
where
    TFunction: FnOnce(TRequest) -> TResponse,
    TRequest: FromWebRequest<TVia>,
    TResponse: IntoWebResponse,
{
    fn handle(self, request: types::Request, responder: response::Responder) {
        #[cfg(feature = "log")]
        momento_functions_host_log::init();
        let response = match TRequest::from_web_request(request.into()) {
            Ok(request) => self(request).response(),
            Err(rejection) => rejection,
        };
        // Nothing is left to answer with if this fails: the responder is spent either way.
        let _ = Responder::from(responder).send(response);
    }
}

impl<TFunction, TVia, TRequest, TOutcome> WebHandler<(TVia, TRequest, Responder)> for TFunction
where
    TFunction: FnOnce(TRequest, Responder) -> TOutcome,
    TRequest: FromWebRequest<TVia>,
    TOutcome: StreamingOutcome,
{
    fn handle(self, request: types::Request, responder: response::Responder) {
        #[cfg(feature = "log")]
        momento_functions_host_log::init();
        let responder = Responder::from(responder);
        let unanswered = responder.share();
        let failure = match TRequest::from_web_request(request.into()) {
            Ok(request) => self(request, responder)
                .failure()
                .map(IntoWebResponse::response),
            Err(rejection) => Some(rejection),
        };
        if let Some(failure) = failure {
            // Fails when the function answered before failing, which leaves nothing to do.
            let _ = unanswered.send(failure);
        }
    }
}
