use std::time::{Duration, SystemTime};

use momento_functions_bytes::Data;

use crate::{Client, Command, CommandError, Expiration, Value, milliseconds, reply};

/// # Keys of any type
impl Client {
    /// `DEL`: delete `key`. Returns whether it existed.
    pub fn del(&self, key: impl Into<Data>) -> Result<bool, CommandError> {
        reply::flag(self.command(Command::keyed("DEL", key))?)
    }

    /// `UNLINK`: like [`Client::del`], but frees the memory in the background. Prefer it
    /// for large collections.
    pub fn unlink(&self, key: impl Into<Data>) -> Result<bool, CommandError> {
        reply::flag(self.command(Command::keyed("UNLINK", key))?)
    }

    /// `EXISTS`: whether `key` exists.
    pub fn exists(&self, key: impl Into<Data>) -> Result<bool, CommandError> {
        reply::flag(self.command(Command::keyed("EXISTS", key))?)
    }

    /// `TYPE`: what `key` holds, such as `string`, `hash` or `zset`. `None` if it does not
    /// exist.
    pub fn key_type(&self, key: impl Into<Data>) -> Result<Option<String>, CommandError> {
        match self.command(Command::keyed("TYPE", key))? {
            Value::SimpleString(none) if none == "none" => Ok(None),
            Value::SimpleString(key_type) => Ok(Some(key_type)),
            other => reply::text(other).map(Some),
        }
    }

    /// `PEXPIRE`: expire `key` this long from now. Returns whether it exists.
    ///
    /// Zero deletes it right away.
    pub fn expire(&self, key: impl Into<Data>, ttl: Duration) -> Result<bool, CommandError> {
        let command = Command::keyed("PEXPIRE", key).with(milliseconds::from_duration(ttl));
        reply::flag(self.command(command)?)
    }

    /// `PEXPIREAT`: expire `key` at this moment. Returns whether it exists.
    ///
    /// A moment that has passed deletes it right away.
    pub fn expireat(&self, key: impl Into<Data>, time: SystemTime) -> Result<bool, CommandError> {
        let command = Command::keyed("PEXPIREAT", key).with(milliseconds::from_time(time));
        reply::flag(self.command(command)?)
    }

    /// `PERSIST`: make `key` never expire. Returns whether it was going to.
    pub fn persist(&self, key: impl Into<Data>) -> Result<bool, CommandError> {
        reply::flag(self.command(Command::keyed("PERSIST", key))?)
    }

    /// `PTTL`: how long until `key` expires.
    pub fn ttl(&self, key: impl Into<Data>) -> Result<Expiration<Duration>, CommandError> {
        reply::expiration(
            self.command(Command::keyed("PTTL", key))?,
            Duration::from_millis,
        )
    }

    /// `PEXPIRETIME`: the moment `key` expires.
    pub fn expiretime(&self, key: impl Into<Data>) -> Result<Expiration<SystemTime>, CommandError> {
        reply::expiration(
            self.command(Command::keyed("PEXPIRETIME", key))?,
            milliseconds::to_time,
        )
    }
}
