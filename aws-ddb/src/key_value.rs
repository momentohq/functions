use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::wit::momento::aws_ddb::aws_ddb;

/// DynamoDB value type for keys.
#[derive(Debug, Serialize, Deserialize)]
pub enum KeyValue {
    /// S value.
    #[serde(rename = "S")]
    String(String),
    /// N value.
    #[serde(rename = "N")]
    Number(i64),
    /// B value.
    #[serde(rename = "B")]
    Binary(Vec<u8>),
}

impl From<String> for KeyValue {
    fn from(value: String) -> Self {
        KeyValue::String(value)
    }
}
impl From<&str> for KeyValue {
    fn from(value: &str) -> Self {
        KeyValue::String(value.to_string())
    }
}
impl From<i64> for KeyValue {
    fn from(value: i64) -> Self {
        KeyValue::Number(value)
    }
}
impl From<Vec<u8>> for KeyValue {
    fn from(value: Vec<u8>) -> Self {
        KeyValue::Binary(value)
    }
}
impl From<&[u8]> for KeyValue {
    fn from(value: &[u8]) -> Self {
        KeyValue::Binary(value.to_vec())
    }
}
impl From<KeyValue> for aws_ddb::KeyValue {
    fn from(value: KeyValue) -> Self {
        match value {
            KeyValue::String(s) => aws_ddb::KeyValue::S(s),
            KeyValue::Number(n) => aws_ddb::KeyValue::N(n.to_string()),
            KeyValue::Binary(b) => {
                aws_ddb::KeyValue::B(base64::engine::general_purpose::STANDARD_NO_PAD.encode(b))
            }
        }
    }
}
