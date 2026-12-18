use crate::{Value, wit::momento::valkey::valkey};

/// A lazy stream of [`Value`]s from a bulk Valkey response.
///
/// Implements [`Iterator`] so values are pulled from the host one at a time.
/// Collect into a `Vec` if you need all values at once:
///
/// ```rust,no_run
/// use momento_functions_valkey::{Command, ValkeyError, Value, get_database_client};
///
/// fn members() -> Result<Vec<Value>, ValkeyError> {
///     let client = get_database_client("my-database")?;
///     let mut command = Command::builder("SMEMBERS");
///     command.argument("my_set");
///     match client.command(command)? {
///         Value::Bulk(bulk) => Ok(bulk.collect()),
///         _ => Ok(Vec::new()),
///     }
/// }
/// ```
pub struct Bulk {
    stream: valkey::ResponseStream,
}

impl Iterator for Bulk {
    type Item = Value;

    fn next(&mut self) -> Option<Self::Item> {
        self.stream.next().map(Into::into)
    }
}

impl From<valkey::ResponseStream> for Bulk {
    fn from(stream: valkey::ResponseStream) -> Self {
        Self { stream }
    }
}
