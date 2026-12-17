use std::{env, sync::OnceLock};

use crate::wit::momento::event_function::types::Event;

static ENVIRONMENT: OnceLock<EventEnvironment> = OnceLock::new();

/// Information about the event being handled.
/// ```rust,no_run
/// use momento_functions_guest_event::EventEnvironment;
///
/// let environment = EventEnvironment::load();
/// let event_id = environment.event_id();
/// let attempt = environment.attempt();
/// ```
#[derive(Default)]
pub struct EventEnvironment {
    event_id: String,
    invocation_id: String,
    attempt: u32,
    function_name: String,
}

impl EventEnvironment {
    /// Returns the environment of the current invocation. This is safe to call multiple times.
    ///
    /// Every field is empty if the invocation was not started through [`crate::event_handler!`].
    pub fn load() -> &'static EventEnvironment {
        ENVIRONMENT.get_or_init(EventEnvironment::default)
    }

    pub(crate) fn set_from(event: &Event) {
        let environment = EventEnvironment {
            event_id: event.event_id.clone(),
            invocation_id: event.invocation_id.clone(),
            attempt: event.attempt,
            function_name: env::var("__FUNCTION_NAME").unwrap_or_default(),
        };
        // Each invocation gets a fresh instance, so this is only ever set once.
        let _ = ENVIRONMENT.set(environment);
    }

    /// Stable across delivery attempts. Use it to make handling idempotent.
    pub fn event_id(&self) -> &str {
        &self.event_id
    }

    /// Unique to this attempt.
    pub fn invocation_id(&self) -> &str {
        &self.invocation_id
    }

    /// 1 on first delivery.
    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    /// The name of the function.
    pub fn function_name(&self) -> &str {
        &self.function_name
    }
}
