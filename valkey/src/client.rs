use crate::{Command, ValkeyError, Value, wit::momento::valkey::valkey};

/// A client for a Valkey database or managed cluster in your account.
///
/// Get one with [`get_database_client`] or [`get_managed_cluster_client`].
pub struct Client {
    inner: valkey::Client,
}

impl Client {
    /// Execute a command.
    ///
    /// Accepts a [`Command`] (via convenience constructors or [`Command::builder`]),
    /// or a bare `&str` / `String` for no-argument commands. Only request/reply
    /// commands are supported, and a database accepts fewer commands than a
    /// managed cluster; an unsupported one returns [`ValkeyError::InvalidCommand`].
    ///
    /// # Examples
    /// ________
    /// Using a convenience constructor:
    /// ```rust,no_run
    /// use momento_functions_valkey::{Command, ValkeyError, get_database_client};
    ///
    /// fn store() -> Result<(), ValkeyError> {
    ///     let client = get_database_client("my-database")?;
    ///     client.command(Command::set("my_key", "my_value"))?;
    ///     Ok(())
    /// }
    /// ```
    /// ________
    /// Using the builder for custom commands:
    /// ```rust,no_run
    /// use momento_functions_valkey::{Command, ValkeyError, get_database_client};
    ///
    /// fn rank() -> Result<(), ValkeyError> {
    ///     let client = get_database_client("my-database")?;
    ///     let mut command = Command::builder("ZADD");
    ///     command.argument("my_sorted_set").argument("1.0").argument("member");
    ///     client.command(command)?;
    ///     Ok(())
    /// }
    /// ```
    pub fn command(&self, command: impl Into<Command>) -> Result<Value, ValkeyError> {
        self.inner
            .command(command.into().into())
            .map(Into::into)
            .map_err(Into::into)
    }
}

/// Get a client to the database in your account with this name. Database names
/// are unique across all of the account's capacity pools.
///
/// The database is looked up on every command, so a name that doesn't exist
/// surfaces as [`ValkeyError::DatabaseNotFound`] from [`Client::command`].
///
/// # Examples
/// ________
/// ```rust,no_run
/// use momento_functions_valkey::{Command, ValkeyError, Value, get_database_client};
///
/// fn read() -> Result<(), ValkeyError> {
///     let client = get_database_client("my-database")?;
///     if let Value::Data(value) = client.command(Command::get("my_key"))? {
///         println!("Received {} bytes", value.into_bytes().unwrap_or_default().len());
///     }
///     Ok(())
/// }
/// ```
pub fn get_database_client(database_name: &str) -> Result<Client, ValkeyError> {
    let inner = valkey::get_database_client(database_name)?;
    Ok(Client { inner })
}

/// Get a client to the managed Valkey cluster in your account with this name.
pub fn get_managed_cluster_client(cluster_name: &str) -> Result<Client, ValkeyError> {
    let inner = valkey::get_managed_cluster_client(cluster_name)?;
    Ok(Client { inner })
}
