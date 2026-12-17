use momento_functions_bytes::encoding::Json;
use momento_functions_guest_event::{Event, EventError, EventSuccess, event};

#[derive(serde::Deserialize)]
struct Request {
    _name: String,
}

event!(triggered);
fn triggered(_event: Event<Json<Request>>) -> Result<EventSuccess, EventError> {
    Ok(EventSuccess::Ok)
}
