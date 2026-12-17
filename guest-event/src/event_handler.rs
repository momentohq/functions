use crate::{FromEvent, IntoEventResult, wit::momento::event_function::types};

/// Create a handler for a Momento Event Function.
///
/// Your handler receives the event's payload as any type for which
/// [`Extract`](momento_functions_bytes::encoding::Extract) is implemented. Wrap that type in
/// [`Event`](crate::Event) to also get the event ID and the delivery attempt.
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
/// use momento_functions_guest_event::event;
///
/// event!(triggered);
/// fn triggered(_payload: Data) {}
/// ```
///
/// **Typed JSON with result:**
/// ```rust
/// use momento_functions_bytes::encoding::Json;
/// use momento_functions_guest_event::event;
///
/// #[derive(serde::Deserialize)]
/// struct Request { name: String }
///
/// event!(triggered);
/// fn triggered(Json(_req): Json<Request>) -> Result<(), String> {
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
                momento_functions_guest_event::EventHandler::handle($handler, event)
            }
        }
    };
}

/// The function signatures the [event!] macro accepts.
///
/// `TSignature` only tells the signatures apart; you never name it.
pub trait EventHandler<TSignature> {
    #[doc(hidden)]
    fn handle(self, event: types::Event) -> Result<Option<String>, types::EventError>;
}

impl<TFunction, TVia, TEvent, TResult> EventHandler<(TVia, TEvent)> for TFunction
where
    TFunction: FnOnce(TEvent) -> TResult,
    TEvent: FromEvent<TVia>,
    TResult: IntoEventResult,
{
    fn handle(self, event: types::Event) -> Result<Option<String>, types::EventError> {
        let event = TEvent::from_event(event.into())?;
        Ok(self(event).into_event_result()?)
    }
}
