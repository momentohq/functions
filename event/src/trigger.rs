use momento_functions_bytes::Data;

use crate::{TriggerError, wit::momento::event::event};

/// Trigger an Event Function by name with the given payload.
///
/// Event Functions do not return a value to you; this returns the ID of the event
/// once its payload has been accepted. Whether the event is delivered at most once
/// or retried is set on the Event Function, not here.
///
/// Your function's execution role must allow it to invoke the Event Function.
///
/// # Arguments
/// * `function_name` - The name of the Event Function to trigger.
/// * `payload` - The payload passed to the Event Function.
///
/// # Examples
/// ________
/// Trigger a function with a JSON payload:
/// ```rust,no_run
/// use momento_functions_event::trigger;
///
/// match trigger("put-s3", br#"{"key":"a"}"#.to_vec()) {
///     Ok(event_id) => println!("triggered event {event_id}"),
///     Err(e) => eprintln!("trigger failed: {e}"),
/// }
/// ```
pub fn trigger(
    function_name: impl AsRef<str>,
    payload: impl Into<Data>,
) -> Result<String, TriggerError> {
    Ok(event::trigger(
        function_name.as_ref(),
        payload.into().into(),
    )?)
}
