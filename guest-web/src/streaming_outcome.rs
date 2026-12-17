use crate::WebError;

/// Values returned by a function that takes a [crate::Responder] must implement
/// this trait.
///
/// Implementations are provided for
/// - `()`: for functions that handle their own failures.
/// - `WebResult<()>`: lets you use `?`. An error returned before the function
///   answers becomes the response, as a 500. After that it is too late to change
///   the status, so the response is cut short instead.
pub trait StreamingOutcome {
    fn failure(self) -> Option<WebError>;
}

impl StreamingOutcome for () {
    fn failure(self) -> Option<WebError> {
        None
    }
}

impl StreamingOutcome for Result<(), WebError> {
    fn failure(self) -> Option<WebError> {
        self.err()
    }
}
