use std::time::{Duration, SystemTime};

use crate::{CommandBuilder, milliseconds};

/// When hash fields being written should expire.
///
/// With an expiry that has already passed, Valkey does not keep what you write, and
/// deletes what was there before. That is not an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetExpiry {
    /// This long from now. Zero has already passed.
    In(Duration),
    /// At this moment.
    At(SystemTime),
    /// Whenever the value being replaced would have.
    Keep,
}

impl SetExpiry {
    pub(crate) fn append_to(self, command: CommandBuilder) -> CommandBuilder {
        match self {
            SetExpiry::In(ttl) => command.with("PX").with(milliseconds::from_duration(ttl)),
            SetExpiry::At(time) => command.with("PXAT").with(milliseconds::from_time(time)),
            SetExpiry::Keep => command.with("KEEPTTL"),
        }
    }
}
