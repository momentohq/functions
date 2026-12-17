use momento_functions_bytes::Data;
use momento_functions_guest_event::event;

event!(triggered);
fn triggered(_payload: Data) {}
