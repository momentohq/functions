//! Host interfaces for working with Momento Serverless Cache.
//!
//! This crate provides interfaces like get() and set(), integrated with
//! the momento-functions-bytes crate for efficient buffer management.
//!
//! Functions are not attached to a cache, so every call names the cache it
//! targets. Calls run as your function's execution role, which must allow them.

mod cache_error;
mod cache_interfaces;
mod cache_limit;
mod errors;
mod set_if;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use cache_error::CacheError;
pub use cache_interfaces::{delete, get, get_with_hash, set, set_if, set_if_hash};
pub use cache_limit::CacheLimit;
pub use errors::{
    CacheDeleteError, CacheGetError, CacheGetWithHashError, CacheSetError, CacheSetIfError,
    CacheSetIfHashError,
};
pub use set_if::{
    ConditionalSetResult, GetWithHashValue, SetIfCondition, SetIfHashCondition, SetIfHashResult,
};
