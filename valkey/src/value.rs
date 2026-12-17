use momento_functions_bytes::Data;

use crate::wit::momento::valkey::valkey::{ResponseStream as WitResponseStream, Value as WitValue};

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

impl Value {
    /// The name of this kind of value, for error messages.
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Int(_) => "int",
            Value::Data(_) => "data",
            Value::Bulk(_) => "bulk",
            Value::Ok => "ok",
            Value::SimpleString(_) => "simple-string",
            Value::SimpleError(_) => "simple-error",
        }
    }
}

impl From<WitValue> for Value {
    fn from(value: WitValue) -> Self {
        match value {
            WitValue::Nil => Value::Nil,
            WitValue::Int(i) => Value::Int(i),
            WitValue::Data(buffer) => Value::Data(Data::from(buffer)),
            WitValue::Ok => Value::Ok,
            WitValue::SimpleString(s) => Value::SimpleString(s),
            WitValue::SimpleError(s) => Value::SimpleError(s),
            WitValue::Bulk(stream) => Value::Bulk(Bulk {
                source: BulkSource::Host(stream),
            }),
        }
    }
}

/// A lazy stream of [`Value`]s from a bulk Valkey response.
///
/// Implements [`Iterator`] so values are pulled from the host one at a time.
/// Collect into a `Vec` if you need all values at once:
///
/// ```rust,no_run
/// use momento_functions_valkey::{get_managed_cluster_client, Command, Value};
///
/// let client = match get_managed_cluster_client("my-cluster") {
///     Ok(client) => client,
///     Err(e) => {
///         eprintln!("no cluster client: {e}");
///         return;
///     }
/// };
/// match client.command(Command::new("SMEMBERS", ["my_set"])) {
///     Ok(Value::Bulk(bulk)) => {
///         let all: Vec<Value> = bulk.collect();
///     }
///     Ok(_) => {}
///     Err(e) => eprintln!("command failed: {e}"),
/// }
/// ```
pub struct Bulk {
    source: BulkSource,
}

enum BulkSource {
    Host(WitResponseStream),
    Local(std::vec::IntoIter<Value>),
}

impl Iterator for Bulk {
    type Item = Value;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.source {
            BulkSource::Host(stream) => stream.next().map(Value::from),
            BulkSource::Local(values) => values.next(),
        }
    }
}

impl From<Vec<Value>> for Bulk {
    fn from(values: Vec<Value>) -> Self {
        Self {
            source: BulkSource::Local(values.into_iter()),
        }
    }
}
