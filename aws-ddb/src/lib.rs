//! Host interfaces for working with AWS DynamoDB.
//!
//! This crate provides a [`DynamoDBClient`] for putting and getting items in DynamoDB,
//! using Momento's host-provided AWS communication channel.
//!
//! It is recommended that you write type bindings for the types in your tables.
//! See the examples on [`Item`] for how to do this.

mod attribute_value;
mod binary_conversion_error;
mod client;
mod conversion_error;
mod ddb_error;
mod dynamodb_error;
mod get_item_error;
mod item;
mod key;
mod key_value;
mod numeric_conversion_error;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use attribute_value::AttributeValue;
pub use binary_conversion_error::BinaryConversionError;
pub use client::DynamoDBClient;
pub use conversion_error::ConversionError;
pub use ddb_error::DdbError;
pub use dynamodb_error::DynamoDBError;
pub use get_item_error::GetItemError;
pub use item::Item;
pub use key::Key;
pub use key_value::KeyValue;
pub use numeric_conversion_error::NumericConversionError;

pub use momento_functions_aws_auth::{
    AuthError, CredentialsProvider, RetryConfig, RetryPolicy, RetryPolicyError,
};
