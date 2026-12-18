//! Host interfaces for Valkey databases and managed Valkey clusters.
//!
//! Get a [`Client`] with [`get_database_client`] or [`get_managed_cluster_client`],
//! then run commands with [`Client::command`]. Commands run as your function's
//! execution role, which must allow them.

mod bulk;
mod client;
mod command;
mod command_builder;
mod valkey_error;
mod value;

/// Internal module for WIT bindings.
#[doc(hidden)]
pub mod wit;

pub use bulk::Bulk;
pub use client::{Client, get_database_client, get_managed_cluster_client};
pub use command::Command;
pub use command_builder::CommandBuilder;
pub use momento_functions_bytes::Data;
pub use valkey_error::ValkeyError;
pub use value::Value;
