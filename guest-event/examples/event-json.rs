use momento_functions_bytes::encoding::Json;
use momento_functions_guest_event::event_handler;

#[derive(serde::Deserialize)]
struct Request {
    _name: String,
}

event_handler!(triggered);
fn triggered(Json(_req): Json<Request>) -> Result<(), String> {
    Ok(())
}
