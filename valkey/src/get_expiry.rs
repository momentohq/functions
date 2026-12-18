use std::time::{Duration, SystemTime};

use crate::{CommandBuilder, milliseconds};

/// The new expiry for something being read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetExpiry {
    /// Expire this long from now. Zero deletes a hash field right away, and is an error for
    /// a string.
    In(Duration),
    /// Expire at this moment. One that has passed deletes it right away.
    At(SystemTime),
    /// Never expire.
    Never,
}

impl GetExpiry {
    pub(crate) fn append_to(self, command: CommandBuilder) -> CommandBuilder {
        match self {
            GetExpiry::In(ttl) => command.with("PX").with(milliseconds::from_duration(ttl)),
            GetExpiry::At(time) => command.with("PXAT").with(milliseconds::from_time(time)),
            GetExpiry::Never => command.with("PERSIST"),
        }
    }
}
