/// How an event function reports that it handled its event.
#[derive(Debug)]
pub enum EventSuccess {
    Ok,
    /// The note is written to the function's log alongside the success.
    OkNote(String),
}

impl From<EventSuccess> for Option<String> {
    fn from(success: EventSuccess) -> Self {
        match success {
            EventSuccess::Ok => None,
            EventSuccess::OkNote(note) => Some(note),
        }
    }
}
