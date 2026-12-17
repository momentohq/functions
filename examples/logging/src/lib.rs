use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebResult, invoke};

#[derive(serde::Deserialize, Debug)]
struct Request {
    name: String,
}

#[derive(serde::Serialize)]
struct Response {
    message: String,
}

invoke!(greet);
fn greet(Json(request): Json<Request>) -> WebResult<Json<Response>> {
    // Destinations and levels come from the function's configuration, not from code.
    momento_functions_host_log::init()?;

    log::info!("Received request: {request:?}");

    Ok(Json(Response {
        message: format!("Hello, {}!", request.name),
    }))
}
