use momento_functions_bytes::{Data, encoding::Extract};

use crate::{Event, EventFailure};

/// What a function implemented with the [crate::event!] macro can accept: a
/// payload, or an [Event] carrying one.
///
/// `TVia` only tells the two apart; you never name it.
pub trait FromEvent<TVia>: Sized {
    /// On failure, what is reported to the host instead of running the function.
    fn from_event(event: Event<Data>) -> Result<Self, EventFailure>;
}

#[doc(hidden)]
pub struct ViaPayload;

#[doc(hidden)]
pub struct ViaEvent;

impl<TPayload: Extract> FromEvent<ViaPayload> for TPayload {
    fn from_event(event: Event<Data>) -> Result<Self, EventFailure> {
        event.extract_payload().map(Event::into_payload)
    }
}

impl<TPayload: Extract> FromEvent<ViaEvent> for Event<TPayload> {
    fn from_event(event: Event<Data>) -> Result<Self, EventFailure> {
        event.extract_payload()
    }
}
