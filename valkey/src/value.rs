use momento_functions_bytes::Data;

use crate::wit::momento::valkey::valkey;

/// A response value from a Valkey command.
pub enum Value {
    /// A nil response from the server.
    Nil,
    /// An integer response.
    Int(i64),
    /// Arbitrary binary data.
    Data(Data),
    /// A bulk response of nested values. Implements [`Iterator`] so values
    /// are streamed from the host rather than loaded all at once.
    Bulk(Bulk),
    /// An OK response.
    Ok,
    /// A short, non-binary string.
    SimpleString(String),
    /// A short, non-binary error string.
    SimpleError(String),
}

impl From<valkey::Value> for Value {
    fn from(value: valkey::Value) -> Self {
        match value {
            valkey::Value::Nil => Value::Nil,
            valkey::Value::Int(i) => Value::Int(i),
            valkey::Value::Data(buffer) => Value::Data(buffer.into()),
            valkey::Value::Bulk(stream) => Value::Bulk(Bulk { stream }),
            valkey::Value::Ok => Value::Ok,
            valkey::Value::SimpleString(s) => Value::SimpleString(s),
            valkey::Value::SimpleError(s) => Value::SimpleError(s),
        }
    }
}

/// A lazy stream of [`Value`]s from a bulk Valkey response.
///
/// Implements [`Iterator`] so values are pulled from the host one at a time.
/// Collect into a `Vec` if you need all values at once:
///
/// ```rust,no_run
/// use momento_functions_valkey::{Command, Value, ValkeyError, get_database_client};
///
/// # fn f() -> Result<(), ValkeyError> {
/// let client = get_database_client("my-database")?;
/// let mut command = Command::builder("LRANGE");
/// command.argument("my_list").argument("0").argument("-1");
/// if let Value::Bulk(bulk) = client.command(command)? {
///     let all: Vec<Value> = bulk.collect();
/// }
/// # Ok(())
/// # }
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
