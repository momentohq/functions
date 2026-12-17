//! `web_handler!` used through the `momento-functions` facade, with no other Momento dependency.

use momento_functions::guest_web::{Responder, WebRequest, web_handler};

web_handler!(handler);
fn handler(request: WebRequest, responder: Responder) {
    let _ = responder.send(format!("You called {} {}", request.method, request.path));
}
