use momento_functions_bytes::{Data, encoding::Extract};

use crate::{Event, EventError, EventSuccess, wit::momento::event_function::types};

/// Create a handler for a Momento Event Function.
///
/// Your handler receives an [`Event`], whose payload may be any type for which
/// [`Extract`] is implemented, and returns `Result<EventSuccess, EventError>`.
///
/// If the payload cannot be extracted into your input type, the event fails without a retry.
///
/// **Raw bytes:**
/// ```rust
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::{Event, EventError, EventSuccess, event};
///
/// event!(triggered);
/// fn triggered(_event: Event<Data>) -> Result<EventSuccess, EventError> {
///     Ok(EventSuccess::Ok)
/// }
/// ```
///
/// **Typed JSON, failing on an error:**
/// ```rust
/// use momento_functions_bytes::encoding::Json;
/// use momento_functions_guest_event::{Event, EventError, EventSuccess, event};
///
/// #[derive(serde::Deserialize)]
/// struct Request { count: String }
///
/// event!(triggered);
/// fn triggered(event: Event<Json<Request>>) -> Result<EventSuccess, EventError> {
///     let Json(request) = event.into_payload();
///     let count: u32 = request.count.parse()?;
///     Ok(EventSuccess::OkNote(format!("counted to {count}")))
/// }
/// ```
///
/// **Asking for a retry:**
/// ```rust
/// use std::time::Duration;
///
/// use momento_functions_bytes::Data;
/// use momento_functions_guest_event::{Event, EventError, EventSuccess, event};
///
/// event!(triggered);
/// fn triggered(event: Event<Data>) -> Result<EventSuccess, EventError> {
///     if event.attempt() < 3 {
///         return Err(EventError::Retry {
///             note: Some("not ready yet".to_string()),
///             delay: Some(Duration::from_secs(1)),
///         });
///     }
///     Ok(EventSuccess::Ok)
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
pub fn event_template<TPayload: Extract>(
    event: types::Event,
    handler: fn(Event<TPayload>) -> Result<EventSuccess, EventError>,
) -> Result<Option<String>, types::EventError> {
    #[cfg(feature = "log")]
    momento_functions_host_log::init();
    let event = Event::<Data>::from(event).extract_payload()?;
    Ok(handler(event)?.into())
}
