use momento_functions_bytes::{Data, encoding::Extract};

use crate::{Event, IntoEventResult, wit::momento::event_function::types};

/// Create a handler for a Momento Event Function.
///
/// Your handler receives an [`Event`], whose payload may be any type for which
/// [`Extract`] is implemented.
///
/// It may return
/// - `()`: the event was handled.
/// - `Result<(), E>` for any displayable `E`: an error fails the event without a retry.
/// - `Result<(), EventFailure>`: lets you ask for the event to be delivered again.
/// - `Result<Option<String>, EventFailure>`: also lets you attach a note to a success.
///
/// If the payload cannot be extracted into your input type, the event fails without a retry.
///
/// **Raw bytes:**
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::{Event, event};
///
/// event!(triggered);
/// fn triggered(_event: Event<Data>) {}
/// ```
///
/// **Typed JSON with result:**
/// ```rust
/// use momento_functions_bytes::encoding::Json;
/// use momento_functions_guest_event::{Event, event};
///
/// #[derive(serde::Deserialize)]
/// struct Request { name: String }
///
/// event!(triggered);
/// fn triggered(event: Event<Json<Request>>) -> Result<(), String> {
///     let Json(_request) = event.into_payload();
///     Ok(())
/// }
/// ```
///
/// **Asking for a retry:**
/// ```rust
/// use std::time::Duration;
///
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::{Event, EventFailure, event};
///
/// event!(triggered);
/// fn triggered(event: Event<Data>) -> Result<(), EventFailure> {
///     if event.attempt() < 3 {
///         return Err(EventFailure::Retry {
///             note: Some("not ready yet".to_string()),
///             delay: Some(Duration::from_secs(1)),
///         });
///     }
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! event {
    ($handler: ident) => {
        struct EventFunction;
        momento_functions_guest_event::wit::export_event_function!(EventFunction);

        #[automatically_derived]
        impl momento_functions_guest_event::wit::exports::momento::event_function::handler::Guest for EventFunction {
            fn handle(
                event: momento_functions_guest_event::wit::exports::momento::event_function::handler::Event,
            ) -> Result<
                Option<String>,
                momento_functions_guest_event::wit::exports::momento::event_function::handler::EventError,
            > {
                momento_functions_guest_event::event_template(event, $handler)
            }
        }
    };
}

/// Internal helper for the [`event!`] macro.
#[doc(hidden)]
pub fn event_template<TPayload, TResult>(
    event: types::Event,
    handler: fn(Event<TPayload>) -> TResult,
) -> Result<Option<String>, types::EventError>
where
    TPayload: Extract,
    TResult: IntoEventResult,
{
    let event = Event::<Data>::from(event).extract_payload()?;
    Ok(handler(event).into_event_result()?)
}
