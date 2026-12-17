use thiserror::Error;

use crate::{
    command::Command,
    value::Value,
    wit::momento::valkey::valkey::{self, Client as WitClient, Command as WitCommand},
};

/// An error returned by the host's Valkey interface.
#[derive(Debug, Error)]
pub enum ValkeyError {
    /// No managed cluster with this name exists in the function's account.
    #[error("cluster not found")]
    ClusterNotFound,
    /// No database with this name exists in the function's account.
    #[error("database not found")]
    DatabaseNotFound,
    /// The command name is unknown or unsupported, or its arguments are malformed.
    #[error("invalid command: {0}")]
    InvalidCommand(String),
    /// The command is not enabled, or the caller lacks permission to run it.
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    /// Valkey didn't answer within the allotted time.
    #[error("timed out")]
    Timeout,
    /// The request failed for some other reason.
    #[error("valkey error: {0}")]
    Other(String),
}

impl From<valkey::ValkeyError> for ValkeyError {
    fn from(e: valkey::ValkeyError) -> Self {
        match e {
            valkey::ValkeyError::ClusterNotFound => ValkeyError::ClusterNotFound,
            valkey::ValkeyError::DatabaseNotFound => ValkeyError::DatabaseNotFound,
            valkey::ValkeyError::InvalidCommand(message) => ValkeyError::InvalidCommand(message),
            valkey::ValkeyError::PermissionDenied(message) => {
                ValkeyError::PermissionDenied(message)
            }
            valkey::ValkeyError::Timeout => ValkeyError::Timeout,
            valkey::ValkeyError::Other(message) => ValkeyError::Other(message),
        }
    }
}

/// A client for a managed Valkey cluster or a Momento database.
///
/// Obtain a client using [`get_managed_cluster_client`] or [`get_database_client`].
/// For the common cache-style operations on a database, see [`Database`](crate::Database).
pub struct Client {
    inner: WitClient,
}

impl Client {
    /// Execute a command.
    ///
    /// Accepts a [`Command`] (via convenience constructors or [`Command::builder`]),
    /// or a bare `&str` / `String` for no-argument commands. Only request/reply
    /// commands are supported.
    ///
    /// On a database client, Valkey's own error replies, such as `WRONGTYPE`, come back as
    /// [`Value::SimpleError`], not as an `Err`. A managed cluster client reports them as
    /// [`ValkeyError::Other`] instead, and may answer in RESP3, so replies can be shaped
    /// differently than on a database.
    ///
    /// # Examples
    /// ________
    /// Using a convenience constructor:
    /// ```rust,no_run
    /// use momento_functions_valkey::{get_managed_cluster_client, Command};
    ///
    /// let client = match get_managed_cluster_client("my-cluster") {
    ///     Ok(client) => client,
    ///     Err(e) => {
    ///         eprintln!("no cluster client: {e}");
    ///         return;
    ///     }
    /// };
    /// match client.command(Command::set("my_key", "my_value")) {
    ///     Ok(_) => {}
    ///     Err(e) => eprintln!("command failed: {e}"),
    /// }
    /// ```
    /// ________
    /// Using the builder for custom commands:
    /// ```rust,no_run
    /// use momento_functions_valkey::{get_managed_cluster_client, Command};
    ///
    /// # let client = match get_managed_cluster_client("my-cluster") { Ok(c) => c, Err(_) => return };
    /// let mut cmd = Command::builder("ZADD");
    /// cmd.argument("my_sorted_set").argument("1.0").argument("member");
    /// match client.command(cmd) {
    ///     Ok(_) => {}
    ///     Err(e) => eprintln!("command failed: {e}"),
    /// }
    /// ```
    pub fn command(&self, command: impl Into<Command>) -> Result<Value, ValkeyError> {
        let (command, arguments) = command.into().into_parts();
        let command = WitCommand {
            command,
            arguments: arguments.into_iter().map(Into::into).collect(),
        };
        self.inner
            .command(command)
            .map(Value::from)
            .map_err(Into::into)
    }
}

/// Get a client to the managed Valkey cluster with the given name.
///
/// A missing cluster surfaces from the first [`Client::command`], not here.
///
/// ```rust,no_run
/// use momento_functions_valkey::{get_managed_cluster_client, Value};
///
/// let client = match get_managed_cluster_client("my-cluster") {
///     Ok(client) => client,
///     Err(e) => {
///         eprintln!("no cluster client: {e}");
///         return;
///     }
/// };
/// match client.command("PING") {
///     Ok(Value::SimpleString(s)) => println!("Received: {s}"),
///     Ok(_) => println!("Unexpected response"),
///     Err(e) => eprintln!("ping failed: {e}"),
/// }
/// ```
pub fn get_managed_cluster_client(cluster_name: impl AsRef<str>) -> Result<Client, ValkeyError> {
    Ok(Client {
        inner: valkey::get_managed_cluster_client(cluster_name.as_ref())?,
    })
}

/// Get a client to the Momento database with the given name. Database names are unique across
/// all of the account's capacity pools.
///
/// A missing database surfaces from the first [`Client::command`], not here.
pub fn get_database_client(database_name: impl AsRef<str>) -> Result<Client, ValkeyError> {
    Ok(Client {
        inner: valkey::get_database_client(database_name.as_ref())?,
    })
}
