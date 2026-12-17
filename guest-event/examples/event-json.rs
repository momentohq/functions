use momento_functions_bytes::encoding::Json;
use momento_functions_guest_event::{Event, event};

#[derive(serde::Deserialize)]
struct Request {
    _name: String,
}

event!(triggered);
fn triggered(_event: Event<Json<Request>>) -> Result<(), String> {
    Ok(())
}
