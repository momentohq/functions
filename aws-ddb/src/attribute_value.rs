use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{BinaryConversionError, ConversionError, NumericConversionError};

/// A value within the item object.
#[derive(Debug, Serialize, Deserialize)]
pub enum AttributeValue {
    /// A B value.
    #[serde(rename = "B")]
    Binary(String),
    /// A BOOL value.
    #[serde(rename = "BOOL")]
    Boolean(bool),
    /// A BS value.
    #[serde(rename = "BS")]
    BinarySet(Vec<String>),
    /// An L value.
    #[serde(rename = "L")]
    List(Vec<AttributeValue>),
    /// An M value.
    #[serde(rename = "M")]
    Map(HashMap<String, AttributeValue>),
    /// An N value.
    #[serde(rename = "N")]
    Number(String),
    /// An NS value.
    #[serde(rename = "NS")]
    NumberSet(Vec<String>),
    /// A NULL value.
    #[serde(rename = "NULL")]
    Null(bool),
    /// An S value.
    #[serde(rename = "S")]
    String(String),
    /// An SS value.
    #[serde(rename = "SS")]
    StringSet(Vec<String>),
}

impl AttributeValue {
    fn type_name(&self) -> String {
        match self {
            AttributeValue::Binary(_) => "Binary".to_string(),
            AttributeValue::Boolean(_) => "Boolean".to_string(),
            AttributeValue::BinarySet(_) => "BinarySet".to_string(),
            AttributeValue::List(_) => "List".to_string(),
            AttributeValue::Map(_) => "Map".to_string(),
            AttributeValue::Number(_) => "Number".to_string(),
            AttributeValue::NumberSet(_) => "NumberSet".to_string(),
            AttributeValue::Null(_) => "Null".to_string(),
            AttributeValue::String(_) => "String".to_string(),
            AttributeValue::StringSet(_) => "StringSet".to_string(),
        }
    }
}

impl From<String> for AttributeValue {
    fn from(value: String) -> Self {
        AttributeValue::String(value)
    }
}
impl From<&str> for AttributeValue {
    fn from(value: &str) -> Self {
        AttributeValue::String(value.to_string())
    }
}
impl From<bool> for AttributeValue {
    fn from(value: bool) -> Self {
        AttributeValue::Boolean(value)
    }
}
impl From<Vec<AttributeValue>> for AttributeValue {
    fn from(value: Vec<AttributeValue>) -> Self {
        AttributeValue::List(value)
    }
}
impl<TName> From<HashMap<TName, AttributeValue>> for AttributeValue
where
    TName: Into<String>,
{
    fn from(value: HashMap<TName, AttributeValue>) -> Self {
        AttributeValue::Map(value.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }
}
impl From<i64> for AttributeValue {
    fn from(value: i64) -> Self {
        AttributeValue::Number(value.to_string())
    }
}
impl From<Vec<u8>> for AttributeValue {
    fn from(value: Vec<u8>) -> Self {
        AttributeValue::Binary(base64::engine::general_purpose::STANDARD_NO_PAD.encode(value))
    }
}

impl TryFrom<AttributeValue> for String {
    type Error = ConversionError;
    fn try_from(value: AttributeValue) -> Result<Self, Self::Error> {
        match value {
            AttributeValue::String(s) => Ok(s),
            _ => Err(ConversionError::WrongType {
                actual: value.type_name(),
                expected: "String".to_string(),
            }),
        }
    }
}
impl TryFrom<AttributeValue> for bool {
    type Error = ConversionError;
    fn try_from(value: AttributeValue) -> Result<Self, Self::Error> {
        match value {
            AttributeValue::Boolean(b) => Ok(b),
            _ => Err(ConversionError::WrongType {
                actual: value.type_name(),
                expected: "Boolean".to_string(),
            }),
        }
    }
}
impl TryFrom<AttributeValue> for i64 {
    type Error = NumericConversionError;
    fn try_from(value: AttributeValue) -> Result<Self, Self::Error> {
        match value {
            AttributeValue::Number(n) => n.parse::<i64>().map_err(NumericConversionError::from),
            _ => Err(NumericConversionError::WrongType {
                actual: value.type_name(),
                expected: "Number".to_string(),
            }),
        }
    }
}
impl TryFrom<AttributeValue> for Vec<u8> {
    type Error = BinaryConversionError;
    fn try_from(value: AttributeValue) -> Result<Self, Self::Error> {
        match value {
            AttributeValue::Binary(b) => base64::engine::general_purpose::STANDARD_NO_PAD
                .decode(b)
                .map_err(BinaryConversionError::from),
            _ => Err(BinaryConversionError::WrongType {
                actual: value.type_name(),
                expected: "Binary".to_string(),
            }),
        }
    }
}
