use crate::{
    Command, ValkeyError, Value,
    wit::momento::valkey::valkey::{self, Client as WitClient, Command as WitCommand},
};

/// A client for a Momento Valkey database or managed cluster.
///
/// Obtain one using [`get_database_client`] or [`get_managed_cluster_client`].
///
/// # Typed methods
/// Most methods here send one Valkey command and turn its reply into a Rust type. They
/// are named after the command, so `HGETALL` is [`Client::hgetall`]. Expiry is always in
/// milliseconds, so [`Client::expire`] is really `PEXPIRE`.
///
/// ```rust,no_run
/// use std::time::Duration;
/// use momento_functions_valkey::{SetOptions, get_database_client};
///
/// # fn f() -> Result<(), Box<dyn std::error::Error>> {
/// let client = get_database_client("my-database")?;
/// client.set("greeting", "hello", SetOptions::new().ttl(Duration::from_secs(60)))?;
/// let greeting: Option<String> = client.get("greeting")?;
/// let visits = client.incr("visits")?;
/// # Ok(())
/// # }
/// ```
///
/// Every typed method works on exactly one key, so it is never left half done. Commands
/// that a cluster has to split between nodes, such as `MSET`, `MGET`, `KEYS` and
/// `FLUSHDB`, can stop halfway or see different moments in time. They have no typed
/// method, and neither does anything a database does not allow.
///
/// Passing no items to a method that takes several, such as [`Client::sadd`], is an error.
///
/// # Values
/// String values, hash values, list elements and set members go through [`Encode`] and
/// [`Extract`], so `Json` works for them.
///
/// A method that removes what it returns, such as [`Client::lpop`] or [`Client::getdel`],
/// has already removed it by the time it is extracted. If extracting it fails, it is gone.
/// Ask for [`Data`](crate::Data) if you need to keep hold of it.
///
/// # A command can run twice
/// If the connection to Valkey drops before the reply arrives, the command may be sent
/// again. [`Client::incr`] can then add 2, [`Client::lpop`] can lose an element, and
/// [`Client::set`] with [`if_absent`](crate::SetOptions::if_absent) can find the value it
/// wrote itself and return `false`. A command that returns an error may still have run.
///
/// # Reading your own writes
/// Reads may be answered by a replica, so a read right after a write can miss it.
/// Methods that write and return a value, such as [`Client::incrby`] and
/// [`Client::getdel`], always see the latest data.
///
/// [`Encode`]: momento_functions_bytes::encoding::Encode
/// [`Extract`]: momento_functions_bytes::encoding::Extract
pub struct Client {
    inner: WitClient,
}

impl Client {
    /// Execute any command, without interpreting the reply.
    ///
    /// Use this for commands that have no typed method. Accepts a [`Command`], or a
    /// bare `&str` / `String` for commands with no arguments.
    ///
    /// On a database, Valkey's own error replies come back as
    /// `Ok(`[`Value::SimpleError`]`)`, so check for it. On a managed cluster they are
    /// [`ValkeyError::Other`].
    ///
    /// # Examples
    /// ________
    /// ```rust,no_run
    /// use momento_functions_valkey::{Command, ValkeyError, Value, get_database_client};
    ///
    /// # fn f() -> Result<(), ValkeyError> {
    /// let client = get_database_client("my-database")?;
    /// let mut command = Command::builder("GEOADD");
    /// command
    ///     .argument("offices")
    ///     .argument("-122.33")
    ///     .argument("47.61")
    ///     .argument("seattle");
    /// match client.command(command)? {
    ///     Value::Int(added) => println!("added {added}"),
    ///     Value::SimpleError(message) => eprintln!("valkey refused: {message}"),
    ///     _ => eprintln!("unexpected reply"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn command(&self, command: impl Into<Command>) -> Result<Value, ValkeyError> {
        let Command { command, arguments } = command.into();
        Ok(self
            .inner
            .command(WitCommand {
                command,
                arguments: arguments.into_iter().map(Into::into).collect(),
            })?
            .into())
    }
}

/// Get a client to the Momento Valkey database with this name.
///
/// A database that does not exist may only be reported once you send it a command.
///
/// # Examples
/// ________
/// ```rust,no_run
/// use momento_functions_valkey::get_database_client;
///
/// # fn f() -> Result<(), Box<dyn std::error::Error>> {
/// let client = get_database_client("my-database")?;
/// let value: Option<String> = client.get("my_key")?;
/// # Ok(())
/// # }
/// ```
pub fn get_database_client(database_name: impl AsRef<str>) -> Result<Client, ValkeyError> {
    Ok(Client {
        inner: valkey::get_database_client(database_name.as_ref())?,
    })
}

/// Get a client to the managed Valkey cluster with this name.
///
/// A cluster that does not exist may only be reported once you send it a command.
///
/// # Examples
/// ________
/// ```rust,no_run
/// use momento_functions_valkey::{ValkeyError, Value, get_managed_cluster_client};
///
/// # fn f() -> Result<(), ValkeyError> {
/// let client = get_managed_cluster_client("my-cluster")?;
/// if let Value::SimpleString(pong) = client.command("PING")? {
///     println!("Received: {pong}");
/// }
/// # Ok(())
/// # }
/// ```
pub fn get_managed_cluster_client(cluster_name: impl AsRef<str>) -> Result<Client, ValkeyError> {
    Ok(Client {
        inner: valkey::get_managed_cluster_client(cluster_name.as_ref())?,
    })
}
