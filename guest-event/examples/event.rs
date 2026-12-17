use momento_functions_bytes::Data;
use momento_functions_guest_event::{Event, EventError, EventSuccess, event};

event!(triggered);
fn triggered(_event: Event<Data>) -> Result<EventSuccess, EventError> {
    Ok(EventSuccess::Ok)
}
