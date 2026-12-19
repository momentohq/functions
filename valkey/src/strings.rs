use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{Client, Command, CommandError, GetExpiry, SetOptions, reply};

/// # Strings
impl Client {
    /// `GET`: the value at `key`, or `None` if there is none.
    ///
    /// ```rust,no_run
    /// use momento_functions_bytes::encoding::Json;
    /// use momento_functions_valkey::Client;
    ///
    /// #[derive(serde::Deserialize)]
    /// struct User {
    ///     name: String,
    /// }
    ///
    /// # fn f(client: Client) -> Result<(), Box<dyn std::error::Error>> {
    /// if let Some(Json(user)) = client.get::<Json<User>>("user:1")? {
    ///     println!("{}", user.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn get<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("GET", key))?)
    }

    /// `SET`: write the value at `key`. Returns whether it was written, which is only
    /// `false` when a condition in `options` was not met.
    ///
    /// ```rust,no_run
    /// use std::time::Duration;
    /// use momento_functions_valkey::{Client, SetOptions};
    ///
    /// # fn f(client: Client) -> Result<(), Box<dyn std::error::Error>> {
    /// client.set("greeting", "hello", SetOptions::new())?;
    ///
    /// let lease = SetOptions::new().if_absent().ttl(Duration::from_secs(30));
    /// if client.set("lease", "worker-1", lease)? {
    ///     println!("the lease is ours");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn set<V: Encode>(
        &self,
        key: impl Into<Data>,
        value: V,
        options: SetOptions,
    ) -> Result<bool, CommandError<V::Error>> {
        let command = Command::keyed("SET", key).with_value(value)?;
        reply::written(self.command(options.append_to(command))?)
    }

    /// `GETDEL`: take the value at `key`, deleting it.
    pub fn getdel<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("GETDEL", key))?)
    }

    /// `GETEX`: the value at `key`, changing when it expires.
    pub fn getex<T: Extract>(
        &self,
        key: impl Into<Data>,
        expiry: GetExpiry,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(expiry.append_to(Command::keyed("GETEX", key)))?)
    }

    /// `DELIFEQ`: delete `key` if it holds exactly this value. Returns whether it did.
    ///
    /// This is how to release a lease only if it is still yours.
    pub fn delifeq<V: Encode>(
        &self,
        key: impl Into<Data>,
        value: V,
    ) -> Result<bool, CommandError<V::Error>> {
        reply::flag(self.command(Command::keyed("DELIFEQ", key).with_value(value)?)?)
    }

    /// `INCR`: add 1 to the integer at `key`, starting from 0. Returns the new value.
    pub fn incr(&self, key: impl Into<Data>) -> Result<i64, CommandError> {
        reply::integer(self.command(Command::keyed("INCR", key))?)
    }

    /// `INCRBY`: add to the integer at `key`, starting from 0. Returns the new value.
    pub fn incrby(&self, key: impl Into<Data>, by: i64) -> Result<i64, CommandError> {
        reply::integer(self.command(Command::keyed("INCRBY", key).with(by.to_string()))?)
    }

    /// `INCRBYFLOAT`: add to the number at `key`, starting from 0. Returns the new value.
    pub fn incrbyfloat(&self, key: impl Into<Data>, by: f64) -> Result<f64, CommandError> {
        reply::float(self.command(Command::keyed("INCRBYFLOAT", key).with(format!("{by:?}")))?)
    }

    /// `DECR`: take 1 from the integer at `key`, starting from 0. Returns the new value.
    pub fn decr(&self, key: impl Into<Data>) -> Result<i64, CommandError> {
        reply::integer(self.command(Command::keyed("DECR", key))?)
    }

    /// `DECRBY`: take from the integer at `key`, starting from 0. Returns the new value.
    pub fn decrby(&self, key: impl Into<Data>, by: i64) -> Result<i64, CommandError> {
        reply::integer(self.command(Command::keyed("DECRBY", key).with(by.to_string()))?)
    }

    /// `APPEND`: add bytes to the end of the value at `key`, creating it if needed.
    /// Returns the new length in bytes.
    pub fn append<V: Encode>(
        &self,
        key: impl Into<Data>,
        value: V,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("APPEND", key).with_value(value)?)?)
    }

    /// `STRLEN`: the length in bytes of the value at `key`, or 0 if there is none.
    pub fn strlen(&self, key: impl Into<Data>) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("STRLEN", key))?)
    }

    /// `GETRANGE`: the bytes from `start` to `end` with both included. Negative positions
    /// count back from the end. Empty if there is no value.
    pub fn getrange<T: Extract>(
        &self,
        key: impl Into<Data>,
        start: i64,
        end: i64,
    ) -> Result<T, CommandError<T::Error>> {
        let command = Command::keyed("GETRANGE", key)
            .with(start.to_string())
            .with(end.to_string());
        reply::required(self.command(command)?)
    }

    /// `SETRANGE`: overwrite bytes starting at `offset`, padding with zeros if the value
    /// is shorter than that. Returns the new length in bytes.
    pub fn setrange<V: Encode>(
        &self,
        key: impl Into<Data>,
        offset: u64,
        value: V,
    ) -> Result<u64, CommandError<V::Error>> {
        let command = Command::keyed("SETRANGE", key)
            .with(offset.to_string())
            .with_value(value)?;
        reply::count(self.command(command)?)
    }
}
