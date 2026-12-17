use momento_functions_bytes::encoding::Json;
use momento_functions_guest_event::event;

#[derive(serde::Deserialize)]
struct Request {
    _name: String,
}

event!(triggered);
fn triggered(Json(_req): Json<Request>) -> Result<(), String> {
    Ok(())
}
