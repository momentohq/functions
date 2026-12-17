//! Logs each request it receives. Where the logs go is set when you deploy the
//! function, by giving it a log destination.

use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::invoke;

#[derive(serde::Deserialize, Debug)]
struct Request {
    name: String,
}

#[derive(serde::Serialize)]
struct Response {
    message: String,
}

invoke!(greet);
fn greet(Json(request): Json<Request>) -> Json<Response> {
    momento_functions_host_log::init();

    log::info!("Received request: {request:?}");

    Json(Response {
        message: format!("Hello, {}!", request.name),
    })
}
