//! Host interfaces for Momento Valkey databases and managed clusters.
//!
//! Get a [`Client`] with [`get_database_client`] or [`get_managed_cluster_client`], then
//! call a typed method such as [`Client::get`] or [`Client::zadd`]. For a command that has
//! no typed method, build a [`Command`] and pass it to [`Client::command`].

mod client;
mod command;
mod command_error;
mod expiration;
mod get_expiry;
mod hashes;
mod keys;
mod lists;
mod milliseconds;
mod range_bounds;
mod reply;
mod set_expiry;
mod set_options;
mod sets;
mod sorted_sets;
mod strings;
mod valkey_error;
mod value;
mod zadd_options;
mod zrange;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use client::{Client, get_database_client, get_managed_cluster_client};
pub use command::{Command, CommandBuilder};
pub use command_error::CommandError;
pub use expiration::Expiration;
pub use get_expiry::GetExpiry;
pub use momento_functions_bytes::Data;
pub use set_expiry::SetExpiry;
pub use set_options::SetOptions;
pub use valkey_error::ValkeyError;
pub use value::{Bulk, Value};
pub use zadd_options::ZAddOptions;
pub use zrange::ZRange;
