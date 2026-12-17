//! Logs at every level, and reports which of those levels the function's log
//! destinations accept.
//!
//! The destinations and their levels are set when you deploy the function. Deploy
//! it with a destination at DEBUG and the TRACE line is skipped; deploy it with no
//! destination and nothing is logged at all.

use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebRequest, invoke};

#[derive(serde::Deserialize, Debug)]
struct Request {
    name: String,
}

#[derive(serde::Serialize)]
struct Response {
    message: String,
    most_verbose_level_logged: String,
}

invoke!(greet);
fn greet(request: WebRequest<Json<Request>>) -> Json<Response> {
    momento_functions_host_log::init();

    log::trace!("Handling invocation {}", request.invocation_id());
    log::debug!("Called with {} {}", request.method(), request.path());
    let Json(request) = request.into_body();
    log::info!("Received request: {request:?}");
    log::warn!("Logging a warning message");
    log::error!("Logging an error message");

    // Skip work that only feeds a log line nobody will receive.
    if log::log_enabled!(log::Level::Debug) {
        let letters = request.name.chars().filter(|c| c.is_alphabetic()).count();
        log::debug!("The name has {letters} letters");
    }

    Json(Response {
        message: format!("Hello, {}!", request.name),
        most_verbose_level_logged: log::max_level().to_string(),
    })
}
