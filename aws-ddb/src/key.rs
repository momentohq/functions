use crate::KeyValue;
use crate::wit::momento::aws_ddb::aws_ddb;

/// DynamoDB key type.
pub enum Key {
    /// Hash key only.
    Hash {
        /// Hash key name.
        key: String,
        /// Hash key value.
        value: KeyValue,
    },
    /// Hash and range key.
    HashRange {
        /// Hash key name.
        hash_key: String,
        /// Hash key value.
        hash_value: KeyValue,
        /// Range key name.
        range_key: String,
        /// Range key value.
        range_value: KeyValue,
    },
}

impl<TName, TValue> From<(TName, TValue)> for Key
where
    TName: Into<String>,
    TValue: Into<KeyValue>,
{
    fn from((k, v): (TName, TValue)) -> Self {
        Key::Hash {
            key: k.into(),
            value: v.into(),
        }
    }
}

impl From<Key> for Vec<aws_ddb::KeyAttribute> {
    fn from(value: Key) -> Self {
        match value {
            Key::Hash { key, value } => vec![aws_ddb::KeyAttribute {
                name: key,
                value: value.into(),
            }],
            Key::HashRange {
                hash_key,
                hash_value,
                range_key,
                range_value,
            } => vec![
                aws_ddb::KeyAttribute {
                    name: hash_key,
                    value: hash_value.into(),
                },
                aws_ddb::KeyAttribute {
                    name: range_key,
                    value: range_value.into(),
                },
            ],
        }
    }
}
