use std::{cell::Cell, rc::Rc};

use crate::{
    BodyWriter, IntoWebResponse, ResponseError, SseWriter,
    wit::momento::web_function::{response, types::Header},
};

/// Answers the request. Accept one as your function's second argument when you
/// want to stream the response instead of returning it:
///
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_web::{Responder, SseEvent, WebResult, invoke};
///
/// invoke!(countdown);
/// fn countdown(_body: Data, responder: Responder) -> WebResult<()> {
///     let mut events = responder.sse()?;
///     for remaining in (0..3).rev() {
///         events.send(SseEvent::from_data(remaining.to_string()))?;
///     }
///     events.close()?;
///     Ok(())
/// }
/// ```
///
/// Each method answers the request, so you can only call one of them. If your
/// function returns without calling any, the caller gets a 500.
pub struct Responder {
    // Shared with the code that invoked the function, which answers on the
    // function's behalf when it fails before answering.
    unanswered: Rc<Cell<Option<response::Responder>>>,
}

impl Responder {
    /// Answer with a complete response. A [momento_functions_bytes::Data] body
    /// held on the host streams through as it arrives.
    pub fn send(self, response: impl IntoWebResponse) -> Result<(), ResponseError> {
        let (status, headers, body) = response.response().into_parts();
        Ok(response::Responder::send(
            self.take()?,
            status,
            &wit_headers(headers),
            body.into(),
        )?)
    }

    /// Send the status and headers now, and the body as you write it.
    pub fn stream(
        self,
        status: u16,
        headers: Vec<(String, String)>,
    ) -> Result<BodyWriter, ResponseError> {
        Ok(response::Responder::send_stream(self.take()?, status, &wit_headers(headers))?.into())
    }

    /// Start a stream of server-sent events. This sends a 200 with these headers:
    /// ```text
    /// content-type: text/event-stream
    /// cache-control: no-cache
    /// connection: keep-alive
    /// ```
    pub fn sse(self) -> Result<SseWriter, ResponseError> {
        Ok(response::Responder::sse(self.take()?)?.into())
    }

    pub(crate) fn share(&self) -> Self {
        Self {
            unanswered: self.unanswered.clone(),
        }
    }

    fn take(&self) -> Result<response::Responder, ResponseError> {
        self.unanswered
            .take()
            .ok_or_else(|| ResponseError::Invalid("the request was already answered".to_string()))
    }
}

fn wit_headers(headers: Vec<(String, String)>) -> Vec<Header> {
    headers
        .into_iter()
        .map(|(name, value)| Header { name, value })
        .collect()
}

impl From<response::Responder> for Responder {
    fn from(responder: response::Responder) -> Self {
        Self {
            unanswered: Rc::new(Cell::new(Some(responder))),
        }
    }
}
