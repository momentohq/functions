use momento_functions_bytes::Data;
use momento_functions_guest_event::event_handler;

event_handler!(triggered);
fn triggered(_payload: Data) {}
