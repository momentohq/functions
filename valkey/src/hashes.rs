use std::{
    collections::HashMap,
    time::{Duration, SystemTime},
};

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{
    Client, Command, CommandBuilder, CommandError, Expiration, GetExpiry, SetExpiry, milliseconds,
    reply,
};

/// # Hashes
///
/// Field names come back as `String`. If yours are not UTF-8, read them with
/// [`Client::command`].
impl Client {
    /// `HGET`: the value of one field, or `None` if there is none.
    pub fn hget<T: Extract>(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("HGET", key).with(field))?)
    }

    /// `HMGET`: the values of several fields, in the order you asked for them.
    pub fn hmget<T: Extract>(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<Vec<Option<T>>, CommandError<T::Error>> {
        let command = Command::keyed("HMGET", key).with_all(fields);
        reply::list(self.command(command)?, reply::optional)
    }

    /// `HGETALL`: every field and its value. Empty if there is no hash.
    pub fn hgetall<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<HashMap<String, T>, CommandError<T::Error>> {
        let reply = self.command(Command::keyed("HGETALL", key))?;
        reply::pairs(reply::elements(reply)?, reply::text, reply::required)
    }

    /// `HSET`: write fields, all at once. Returns how many are new.
    ///
    /// ```rust,no_run
    /// # fn f(client: momento_functions_valkey::Client) -> Result<(), Box<dyn std::error::Error>> {
    /// client.hset("user:1", [("name", "Ada"), ("city", "London")])?;
    /// let name: Option<String> = client.hget("user:1", "name")?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn hset<V: Encode>(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = (impl Into<Data>, V)>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(with_entries(Command::keyed("HSET", key), fields)?)?)
    }

    /// `HSETNX`: write one field if it does not exist. Returns whether it was written.
    pub fn hsetnx<V: Encode>(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
        value: V,
    ) -> Result<bool, CommandError<V::Error>> {
        let command = Command::keyed("HSETNX", key)
            .with(field)
            .with_value(value)?;
        reply::flag(self.command(command)?)
    }

    /// `HSETEX`: write fields that expire, all at once.
    pub fn hsetex<V: Encode>(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = (impl Into<Data>, V)>,
        expiry: SetExpiry,
    ) -> Result<(), CommandError<V::Error>> {
        let fields: Vec<_> = fields.into_iter().collect();
        let command = expiry
            .append_to(Command::keyed("HSETEX", key))
            .with("FIELDS")
            .with(fields.len().to_string());
        // The reply only says whether a condition was met, and this has none.
        reply::integer(self.command(with_entries(command, fields)?)?).map(|_| ())
    }

    /// `HGETEX`: the values of several fields, changing when those fields expire.
    pub fn hgetex<T: Extract>(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
        expiry: GetExpiry,
    ) -> Result<Vec<Option<T>>, CommandError<T::Error>> {
        let command = with_fields(expiry.append_to(Command::keyed("HGETEX", key)), fields);
        reply::list(self.command(command)?, reply::optional)
    }

    /// `HGETDEL`: take the values of several fields, deleting them.
    pub fn hgetdel<T: Extract>(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<Vec<Option<T>>, CommandError<T::Error>> {
        let command = with_fields(Command::keyed("HGETDEL", key), fields);
        reply::list(self.command(command)?, reply::optional)
    }

    /// `HDEL`: delete fields. Returns how many existed.
    pub fn hdel(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("HDEL", key).with_all(fields))?)
    }

    /// `HEXISTS`: whether the field exists.
    pub fn hexists(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
    ) -> Result<bool, CommandError> {
        reply::flag(self.command(Command::keyed("HEXISTS", key).with(field))?)
    }

    /// `HLEN`: how many fields there are.
    pub fn hlen(&self, key: impl Into<Data>) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("HLEN", key))?)
    }

    /// `HSTRLEN`: the length in bytes of a field's value, or 0 if there is none.
    pub fn hstrlen(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
    ) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("HSTRLEN", key).with(field))?)
    }

    /// `HKEYS`: every field name.
    pub fn hkeys(&self, key: impl Into<Data>) -> Result<Vec<String>, CommandError> {
        reply::list(self.command(Command::keyed("HKEYS", key))?, reply::text)
    }

    /// `HVALS`: every value, without the field names.
    pub fn hvals<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        reply::list(self.command(Command::keyed("HVALS", key))?, reply::required)
    }

    /// `HRANDFIELD`: the names of up to `count` different fields, at random. A negative
    /// `count` gives exactly that many, possibly with repeats.
    pub fn hrandfield(
        &self,
        key: impl Into<Data>,
        count: i64,
    ) -> Result<Vec<String>, CommandError> {
        let command = Command::keyed("HRANDFIELD", key).with(count.to_string());
        reply::list(self.command(command)?, reply::text)
    }

    /// `HINCRBY`: add to the integer in a field, starting from 0. Returns the new value.
    pub fn hincrby(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
        by: i64,
    ) -> Result<i64, CommandError> {
        let command = Command::keyed("HINCRBY", key)
            .with(field)
            .with(by.to_string());
        reply::integer(self.command(command)?)
    }

    /// `HINCRBYFLOAT`: add to the number in a field, starting from 0. Returns the new value.
    pub fn hincrbyfloat(
        &self,
        key: impl Into<Data>,
        field: impl Into<Data>,
        by: f64,
    ) -> Result<f64, CommandError> {
        let command = Command::keyed("HINCRBYFLOAT", key)
            .with(field)
            .with(format!("{by:?}"));
        reply::float(self.command(command)?)
    }

    /// `HPEXPIRE`: expire fields this long from now. Returns whether each one exists.
    ///
    /// Zero deletes them right away.
    pub fn hexpire(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
        ttl: Duration,
    ) -> Result<Vec<bool>, CommandError> {
        let command = Command::keyed("HPEXPIRE", key).with(milliseconds::from_duration(ttl));
        reply::list(self.command(with_fields(command, fields))?, expiry_applied)
    }

    /// `HPEXPIREAT`: expire fields at this moment. Returns whether each one exists.
    ///
    /// A moment that has passed deletes them right away.
    pub fn hexpireat(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
        time: SystemTime,
    ) -> Result<Vec<bool>, CommandError> {
        let command = Command::keyed("HPEXPIREAT", key).with(milliseconds::from_time(time));
        reply::list(self.command(with_fields(command, fields))?, expiry_applied)
    }

    /// `HPERSIST`: make fields never expire. Returns whether each one was going to.
    pub fn hpersist(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<Vec<bool>, CommandError> {
        let command = with_fields(Command::keyed("HPERSIST", key), fields);
        reply::list(self.command(command)?, reply::flag)
    }

    /// `HPTTL`: how long until each field expires.
    pub fn httl(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<Vec<Expiration<Duration>>, CommandError> {
        let command = with_fields(Command::keyed("HPTTL", key), fields);
        reply::list(self.command(command)?, |value| {
            reply::expiration(value, Duration::from_millis)
        })
    }

    /// `HPEXPIRETIME`: the moment each field expires.
    pub fn hexpiretime(
        &self,
        key: impl Into<Data>,
        fields: impl IntoIterator<Item = impl Into<Data>>,
    ) -> Result<Vec<Expiration<SystemTime>>, CommandError> {
        let command = with_fields(Command::keyed("HPEXPIRETIME", key), fields);
        reply::list(self.command(command)?, |value| {
            reply::expiration(value, milliseconds::to_time)
        })
    }
}

/// `FIELDS count field...`, as the newer hash commands take them.
fn with_fields(
    command: CommandBuilder,
    fields: impl IntoIterator<Item = impl Into<Data>>,
) -> CommandBuilder {
    let fields: Vec<Data> = fields.into_iter().map(Into::into).collect();
    command
        .with("FIELDS")
        .with(fields.len().to_string())
        .with_all(fields)
}

/// `field value...`
fn with_entries<V: Encode>(
    command: CommandBuilder,
    entries: impl IntoIterator<Item = (impl Into<Data>, V)>,
) -> Result<CommandBuilder, CommandError<V::Error>> {
    entries
        .into_iter()
        .try_fold(command, |command, (field, value)| {
            command.with(field).with_value(value)
        })
}

/// 1 is an expiry set, 2 is a field deleted because the expiry had passed, and -2 is a
/// field that does not exist.
fn expiry_applied(value: crate::Value) -> Result<bool, CommandError> {
    Ok(reply::integer(value)? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_counted() {
        let command = with_fields(Command::keyed("HPTTL", "k"), ["a", "b"]);
        assert_eq!(command.words(), "HPTTL k FIELDS 2 a b");
    }

    #[test]
    fn entries_alternate() {
        let command = with_entries(Command::keyed("HSET", "k"), [("a", "1"), ("b", "2")])
            .expect("strings always encode");
        assert_eq!(command.words(), "HSET k a 1 b 2");
    }
}
