//! Cache-style helpers for Momento databases.
//!
//! A Momento database is a Valkey database that the host exposes through
//! [`get_database_client`](crate::get_database_client). [`Database`] wraps that client with
//! one method per legacy Momento cache API (scalars, dictionaries, sets, lists and sorted
//! sets). Each method builds the single RESP command that does the job, sends it, and decodes
//! the reply.
//!
//! # Not supported
//!
//! Some legacy Momento cache APIs have no single-command RESP equivalent. Functions can't send
//! pipelines, and the host rejects `MULTI`/`EXEC` and `EVAL`, so these are left out rather than
//! emulated non-atomically:
//!
//! * `CollectionTtl` (ttl and refresh-on-write) on any dictionary, set, list or sorted set
//!   write, and a TTL on `increment` / `dictionary_increment`. They need a second `PEXPIRE`
//!   applied atomically. Call [`Database::update_ttl`] afterwards, which is not atomic. Field
//!   level TTLs (`HSETEX`) are available through raw [`Command`](crate::Command)s.
//! * `truncate...ToSize` on list pushes and concatenations. It needs a push and an `LTRIM`
//!   atomically.
//! * List pops that return the new list length, which needs a second `LLEN`.
//! * `listErase` by index ranges. There is no single command for it.
//! * `setIfNotEqual`, `setIfPresentAndNotEqual` and `setIfAbsentOrEqual`. `SET` only has `NX`,
//!   `XX` and `IFEQ`, they can't be combined, and there is no "not equal".
//! * `getWithHash` and `setIfHash`. Valkey has no value hashing.
//! * `keysExist` with a boolean per key. `EXISTS` returns a count.
//! * `setBatch` with a TTL. `MSET` has no expiry.
//! * `sortedSetUnionStore`. The host does not allow `ZUNIONSTORE`.
//! * Telling a missing collection from an empty range in `list_fetch` and the sorted set fetches.
//!   Valkey deletes empty collections, so both come back as an empty `Vec`.
//! * Topics and control plane operations such as `createCache`. They aren't available to
//!   Functions.
//!
//! # TTLs
//!
//! A TTL must be between 1 millisecond and 100 years; anything else is rejected with
//! [`DatabaseError::InvalidArgument`] before it is sent. `ttl: None` means no expiry, which is
//! Valkey's behavior. Overwriting a key with a plain `SET`, or `SET ... XX` without a TTL,
//! clears the TTL the key had.
//!
//! # Multiple keys
//!
//! Keys may live in different slots. The host splits a multi-slot `MGET` or `MSET` into one
//! command per slot, and `get_batch` still returns its results in request order. A multi-slot
//! `set_batch` is therefore not atomic. Keep keys that must change together under one
//! `{hash tag}`.
//!
//! # Consistency
//!
//! Reads are not guaranteed to see your own earlier writes. The host may serve read-only
//! commands from a replica in the same availability zone, which can briefly lag the primary, and
//! `get` may be served from the database's gateway cache when one is configured. Don't branch
//! on a read that immediately follows the write it is meant to confirm; the reply to the write
//! itself (for example [`SetIfResult`]) is authoritative.
//!
//! # Permissions
//!
//! [`Database::flush`] runs `FLUSHDB`, which needs write permission on the whole database, all
//! of its items. A role scoped to some items gets `PermissionDenied`.

mod commands;
mod decode;
mod dictionary;
mod list;
mod scalar;
mod set;
mod sorted_set;
mod types;

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{Client, Command, ValkeyError, Value, get_database_client};
pub use types::{DictionaryFields, ItemTtl, ItemType, ScoreBound, SetIfResult, SortedSetOrder};

/// An error from a [`Database`] operation.
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    /// The host could not run the command.
    #[error(transparent)]
    Valkey(#[from] ValkeyError),
    /// Valkey replied with an error, such as `WRONGTYPE` for a key of another kind.
    #[error("valkey replied with an error: {0}")]
    Server(String),
    /// Valkey replied with something other than what the command is documented to return.
    #[error("unexpected reply to {command}: expected {expected}, got {actual}")]
    UnexpectedResponse {
        /// The command that was sent.
        command: &'static str,
        /// What the reply should have been.
        expected: &'static str,
        /// What the reply was.
        actual: &'static str,
    },
    /// A value could not be encoded.
    #[error("failed to encode value: {0}")]
    Encode(Box<dyn std::error::Error + Send + Sync>),
    /// A value could not be read or extracted.
    #[error("failed to read value: {0}")]
    Extract(Box<dyn std::error::Error + Send + Sync>),
    /// An argument was rejected before anything was sent.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

/// Cache-style helpers over a Momento database.
///
/// Keys, collection names, fields, members and elements are anything that converts into
/// [`Data`]. Scalar values and dictionary values are anything [`Encode`]. Reads return raw
/// bytes, or any type that is [`Extract`] for the scalar and single-field reads.
///
/// ```rust,no_run
/// use std::time::Duration;
/// use momento_functions_valkey::Database;
///
/// let database = match Database::connect("my-database") {
///     Ok(database) => database,
///     Err(e) => {
///         eprintln!("no database client: {e}");
///         return;
///     }
/// };
/// if let Err(e) = database.set("greeting", "hello", Some(Duration::from_secs(60))) {
///     eprintln!("set failed: {e}");
/// }
/// match database.get::<String>("greeting") {
///     Ok(Some(greeting)) => println!("{greeting}"),
///     Ok(None) => println!("expired"),
///     Err(e) => eprintln!("get failed: {e}"),
/// }
/// ```
pub struct Database {
    client: Client,
}

impl Database {
    /// Get a client to the database in your account with this name.
    ///
    /// A missing database surfaces from the first operation, not here.
    pub fn connect(database_name: impl AsRef<str>) -> Result<Self, ValkeyError> {
        get_database_client(database_name).map(Self::from_client)
    }

    /// Wrap an existing client. The helpers are written for database clients. A managed cluster
    /// client can send these commands too, but it reports Valkey errors as
    /// [`ValkeyError::Other`] rather than [`DatabaseError::Server`].
    pub fn from_client(client: Client) -> Self {
        Self { client }
    }

    /// The underlying client, for commands that these helpers don't cover.
    pub fn client(&self) -> &Client {
        &self.client
    }

    fn execute(&self, command: Command) -> Result<Value, DatabaseError> {
        decode::reject_error(self.client.command(command)?)
    }
}

fn encode<TValue: Encode>(value: TValue) -> Result<Data, DatabaseError> {
    value
        .try_serialize()
        .map_err(|e| DatabaseError::Encode(Box::new(e)))
}

fn extract<TValue: Extract>(data: Data) -> Result<TValue, DatabaseError> {
    TValue::extract(data).map_err(|e| DatabaseError::Extract(Box::new(e)))
}

const _: fn() = || {
    fn assert<T: Send + Sync + std::error::Error + 'static>() {}
    assert::<DatabaseError>();
    assert::<ValkeyError>();
};
