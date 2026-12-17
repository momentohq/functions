//! `event_handler!` used through the `momento-functions` facade, with no other Momento dependency.

use momento_functions::bytes::Data;
use momento_functions::guest_event::event_handler;

event_handler!(triggered);
fn triggered(_payload: Data) {}
