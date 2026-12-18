use std::convert::Infallible;

use crate::ValkeyError;

/// Why one of [`Client`](crate::Client)'s typed methods failed.
///
/// `E` is the error from encoding or extracting your value. Methods that carry
/// no value of yours leave it as [`Infallible`].
#[derive(Debug, thiserror::Error)]
pub enum CommandError<E: std::error::Error + 'static = Infallible> {
    /// The host did not give back a reply from Valkey.
    ///
    /// On a managed cluster this includes errors from Valkey itself, such as `WRONGTYPE`,
    /// as [`ValkeyError::Other`].
    #[error(transparent)]
    Valkey(#[from] ValkeyError),
    /// A database answered with an error, such as `WRONGTYPE`.
    ///
    /// This is also how a failure to reach the database shows up, timeouts included, so a
    /// write that fails this way may still have run. The message is for people to read: it
    /// is not Valkey's exact wording, so do not match on it.
    #[error("valkey replied with an error: {0}")]
    Reply(String),
    /// Valkey's answer is not one this command is known to give.
    #[error("unexpected reply from valkey, wanted {expected}")]
    UnexpectedReply {
        /// What the answer should have been.
        expected: &'static str,
    },
    /// Your value could not be encoded, or could not be extracted from the reply.
    #[error("failed to convert value")]
    Value(#[source] E),
}
