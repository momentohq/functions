//! Server-Sent Events proxy.
//!
//! Reads an SSE stream from an upstream server and relays each event to the
//! caller as it arrives. The caller's method, headers and body are forwarded to
//! the upstream.
//!
//! Required env var: `UPSTREAM_SSE_URL` - the upstream SSE endpoint to proxy.
//!
//! ```bash
//! curl -N https://api.functions.$MOMENTO_CELL_HOSTNAME/function/sse-proxy \
//!   -H "authorization: $MOMENTO_API_KEY"
//! ```

use momento_functions_bytes::Data;
use momento_functions_guest_web::{Responder, SseEvent, WebError, WebRequest, WebResult, invoke};
use momento_functions_http::{Method, Request, invoke as http_invoke, sse::SseStream};

invoke!(proxy);
fn proxy(request: WebRequest<Data>, responder: Responder) -> WebResult<()> {
    let upstream_url = std::env::var("UPSTREAM_SSE_URL")
        .map_err(|_| WebError::message("UPSTREAM_SSE_URL is not configured"))?;

    let forwarded_headers: Vec<(String, String)> = request
        .headers()
        .entries()
        .into_iter()
        // Let the upstream pick an encoding the host can relay.
        .filter(|(name, _)| !name.eq_ignore_ascii_case("accept-encoding"))
        .collect();

    // The host accepts any method name, so the caller's passes straight through.
    let method = Method::Other(request.method().to_string());
    let upstream = http_invoke(
        Request::new(upstream_url, method)
            .with_headers(forwarded_headers)
            .with_body(request.into_body()),
    )?;

    // Fail before the event stream starts, so the caller gets a plain HTTP error
    // rather than a half-open stream.
    if !(200..300).contains(&upstream.status) {
        return Err(WebError::message(format!(
            "upstream returned {} before streaming could begin",
            upstream.status
        )));
    }

    let mut events = responder.sse()?;
    for upstream_event in SseStream::from_data(upstream.body) {
        let upstream_event = upstream_event?;

        let mut forwarded = SseEvent::from_data(upstream_event.data_raw().unwrap_or_default());
        if let Some(name) = upstream_event.event() {
            forwarded = forwarded.with_event(name);
        }
        if let Some(id) = upstream_event.event_id() {
            forwarded = forwarded.with_event_id(id);
        }
        events.send(forwarded)?;
    }
    events.close()?;

    Ok(())
}
