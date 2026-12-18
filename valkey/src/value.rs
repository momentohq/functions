use momento_functions_bytes::Data;

use crate::{Bulk, wit::momento::valkey::valkey};

/// A response value from a Valkey command.
pub enum Value {
    /// A nil response from the server.
    Nil,
    /// An integer response.
    Int(i64),
    /// Arbitrary binary data, read from the host when you ask for it.
    Data(Data),
    /// A bulk response of nested values. Implements [`Iterator`] so values
    /// are streamed from the host rather than loaded all at once.
    Bulk(Bulk),
    /// An OK response.
    Ok,
    /// A short, non-binary string.
    SimpleString(String),
    /// A short, non-binary error string, such as a `WRONGTYPE` reply.
    SimpleError(String),
}

impl From<valkey::Value> for Value {
    fn from(value: valkey::Value) -> Self {
        match value {
            valkey::Value::Nil => Value::Nil,
            valkey::Value::Int(int) => Value::Int(int),
            valkey::Value::Data(buffer) => Value::Data(buffer.into()),
            valkey::Value::Bulk(stream) => Value::Bulk(stream.into()),
            valkey::Value::Ok => Value::Ok,
            valkey::Value::SimpleString(string) => Value::SimpleString(string),
            valkey::Value::SimpleError(error) => Value::SimpleError(error),
        }
    }
}
