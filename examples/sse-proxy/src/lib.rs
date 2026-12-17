//! Server-Sent Events proxy.
//!
//! Reads an SSE stream from an upstream server. Relays events back to the
//! caller after repackaging them.
//! The caller's request headers are forwarded to the upstream untouched,
//! except for `x-momento-authorization`.
//!
//! Required env var: `UPSTREAM_SSE_URL` - the upstream SSE endpoint to proxy.
//!
//! ```bash
//! curl -N https://api.functions.$MOMENTO_CELL_HOSTNAME/function/sse-proxy \
//!   -H "authorization: $MOMENTO_API_KEY"
//! ```

use momento_functions_guest_web::{Responder, SseEvent, WebRequest, WebResponse, web_handler};
use momento_functions_http::sse::SseStream;
use momento_functions_http::{Request, invoke as http_invoke};

web_handler!(proxy);
fn proxy(request: WebRequest, responder: Responder) {
    let Ok(upstream_url) = std::env::var("UPSTREAM_SSE_URL") else {
        reject(responder, 500, "UPSTREAM_SSE_URL is not configured");
        return;
    };

    // Forward every caller header to the upstream except Momento's auth header.
    let forwarded_headers: Vec<(String, String)> = request
        .headers
        .to_string_map()
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("x-momento-authorization"))
        // There seems to be an issue with anthropic's gzip encoding, which is what I'm experimenting with.
        .filter(|(name, _)| !name.eq_ignore_ascii_case("accept-encoding")) // let the upstream decide how to encode the response
        .collect();

    // Open the upstream stream, mirroring the caller's method, headers, and body.
    let upstream = match http_invoke(
        Request::new(upstream_url, request.method.as_str())
            .with_headers(forwarded_headers)
            .with_body(request.body),
    ) {
        Ok(upstream) => upstream,
        Err(e) => {
            reject(responder, 502, &format!("upstream request failed: {e}"));
            return;
        }
    };

    // Surface upstream failures before we commit to an SSE response, so the caller
    // gets a normal HTTP error rather than a half-open event stream.
    if !(200..300).contains(&upstream.status) {
        reject(
            responder,
            502,
            &format!(
                "upstream returned {} before streaming could begin",
                upstream.status
            ),
        );
        return;
    }

    let Ok(mut sse) = responder.sse() else {
        return;
    };

    // Iterate the upstream events as they arrive and relay each one downstream.
    for upstream_result in SseStream::from_data(upstream.body) {
        let upstream_event = match upstream_result {
            Ok(event) => event,
            Err(e) => {
                sse.fail(502, format!("upstream SSE error: {e}"));
                return;
            }
        };

        // Preserve whichever fields the upstream event carried.
        let mut forwarded = SseEvent::from_data(upstream_event.data_raw().unwrap_or_default());
        if let Some(name) = upstream_event.event() {
            forwarded = forwarded.with_event(name);
        }
        if let Some(id) = upstream_event.event_id() {
            forwarded = forwarded.with_event_id(id);
        }

        if sse.send(forwarded).is_err() {
            // The caller went away; there is nobody left to relay to.
            return;
        }
    }

    let _ = sse.close();
}

fn reject(responder: Responder, status: u16, message: &str) {
    // Encoding a string can't fail.
    let Ok(response) = WebResponse::new().with_status(status).with_body(message);
    let _ = responder.send(response);
}
