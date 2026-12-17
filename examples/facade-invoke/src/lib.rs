//! `invoke!` used through the `momento-functions` facade, with no other Momento dependency.

use momento_functions::bytes::Data;
use momento_functions::guest_web::invoke;

invoke!(ping);
fn ping(_payload: Data) -> &'static str {
    "pong"
}
