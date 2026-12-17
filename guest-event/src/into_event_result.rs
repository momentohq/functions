use crate::EventFailure;

/// Values returned by a function implemented with the [crate::event!] macro must implement this trait.
///
/// The `Ok` value is an optional note the host records alongside the success.
pub trait IntoEventResult {
    fn into_event_result(self) -> Result<Option<String>, EventFailure>;
}

impl IntoEventResult for () {
    fn into_event_result(self) -> Result<Option<String>, EventFailure> {
        Ok(None)
    }
}

/// An error fails the event without a retry, with the error's text as the note.
impl<E: std::fmt::Display> IntoEventResult for Result<(), E> {
    fn into_event_result(self) -> Result<Option<String>, EventFailure> {
        self.map(|()| None).map_err(|error| EventFailure::Failed {
            note: Some(error.to_string()),
        })
    }
}

impl IntoEventResult for Result<(), EventFailure> {
    fn into_event_result(self) -> Result<Option<String>, EventFailure> {
        self.map(|()| None)
    }
}

impl IntoEventResult for Result<Option<String>, EventFailure> {
    fn into_event_result(self) -> Result<Option<String>, EventFailure> {
        self
    }
}
