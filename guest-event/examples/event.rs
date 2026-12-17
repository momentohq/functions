use momento_functions_bytes::Data;
use momento_functions_guest_event::{Event, event};

event!(triggered);
fn triggered(_event: Event<Data>) {}
