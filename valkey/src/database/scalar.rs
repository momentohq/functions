use std::time::Duration;

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use super::{
    Database, DatabaseError, ItemTtl, ItemType,
    commands::{self, ExpireCondition, SetCondition},
    decode, encode, extract,
};

/// Scalar values and keys.
impl Database {
    /// Get the value at `key`, or `None` if there isn't one. (`GET`)
    pub fn get<TValue: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<TValue>, DatabaseError> {
        let value = self.execute(commands::get(key.into()))?;
        decode::optional_data("GET", value)?
            .map(extract)
            .transpose()
    }

    /// Set the value at `key`. With `ttl: None` the key never expires. (`SET`)
    pub fn set<TValue: Encode>(
        &self,
        key: impl Into<Data>,
        value: TValue,
        ttl: Option<Duration>,
    ) -> Result<(), DatabaseError> {
        let command = commands::set(key.into(), encode(value)?, ttl, SetCondition::Always)?;
        decode::ok("SET", self.execute(command)?)
    }

    /// Set the value only if the key does not exist. (`SET ... NX`)
    pub fn set_if_absent<TValue: Encode>(
        &self,
        key: impl Into<Data>,
        value: TValue,
        ttl: Option<Duration>,
    ) -> Result<super::SetIfResult, DatabaseError> {
        self.set_conditionally(key.into(), value, ttl, SetCondition::IfAbsent)
    }

    /// Set the value only if the key already exists. (`SET ... XX`)
    pub fn set_if_present<TValue: Encode>(
        &self,
        key: impl Into<Data>,
        value: TValue,
        ttl: Option<Duration>,
    ) -> Result<super::SetIfResult, DatabaseError> {
        self.set_conditionally(key.into(), value, ttl, SetCondition::IfPresent)
    }

    /// Set the value only if the key exists and its current value equals `equal_to`.
    /// (`SET ... IFEQ`)
    pub fn set_if_equal<TValue: Encode>(
        &self,
        key: impl Into<Data>,
        value: TValue,
        equal_to: impl Into<Data>,
        ttl: Option<Duration>,
    ) -> Result<super::SetIfResult, DatabaseError> {
        self.set_conditionally(
            key.into(),
            value,
            ttl,
            SetCondition::IfEqual(equal_to.into()),
        )
    }

    fn set_conditionally<TValue: Encode>(
        &self,
        key: Data,
        value: TValue,
        ttl: Option<Duration>,
        condition: SetCondition,
    ) -> Result<super::SetIfResult, DatabaseError> {
        let command = commands::set(key, encode(value)?, ttl, condition)?;
        decode::stored("SET", self.execute(command)?)
    }

    /// Delete the key. Returns whether it existed. (`DEL`)
    pub fn delete(&self, key: impl Into<Data>) -> Result<bool, DatabaseError> {
        let value = self.execute(commands::delete(key.into()))?;
        Ok(decode::count("DEL", value)? > 0)
    }

    /// Delete the key only if its value equals `equal_to`. Returns whether it was deleted.
    /// (`DELIFEQ`)
    pub fn delete_if_equal(
        &self,
        key: impl Into<Data>,
        equal_to: impl Into<Data>,
    ) -> Result<bool, DatabaseError> {
        let value = self.execute(commands::delete_if_equal(key.into(), equal_to.into()))?;
        decode::flag("DELIFEQ", value)
    }

    /// Add `amount` to the integer at `key`, creating it from zero. Returns the new value.
    /// (`INCRBY`)
    pub fn increment(&self, key: impl Into<Data>, amount: i64) -> Result<i64, DatabaseError> {
        let value = self.execute(commands::increment(key.into(), amount))?;
        decode::integer("INCRBY", value)
    }

    /// Get several values at once, `None` for each key without one. (`MGET`)
    pub fn get_batch<TValue: Extract, TKey: Into<Data>>(
        &self,
        keys: impl IntoIterator<Item = TKey>,
    ) -> Result<Vec<Option<TValue>>, DatabaseError> {
        let value = self.execute(commands::get_batch(keys)?)?;
        decode::optional_data_list("MGET", value)?
            .into_iter()
            .map(|data| data.map(extract).transpose())
            .collect()
    }

    /// Set several values at once, without a TTL. (`MSET`)
    pub fn set_batch<TKey: Into<Data>, TValue: Encode>(
        &self,
        items: impl IntoIterator<Item = (TKey, TValue)>,
    ) -> Result<(), DatabaseError> {
        let items = items
            .into_iter()
            .map(|(key, value)| Ok((key.into(), encode(value)?)))
            .collect::<Result<Vec<_>, DatabaseError>>()?;
        decode::ok("MSET", self.execute(commands::set_batch(items)?)?)
    }

    /// The kind of value at `key`, or `None` if there is no such key. (`TYPE`)
    pub fn item_get_type(&self, key: impl Into<Data>) -> Result<Option<ItemType>, DatabaseError> {
        let value = self.execute(commands::item_get_type(key.into()))?;
        decode::item_type("TYPE", value)
    }

    /// How long until `key` expires. (`PTTL`)
    pub fn item_get_ttl(&self, key: impl Into<Data>) -> Result<ItemTtl, DatabaseError> {
        let value = self.execute(commands::item_get_ttl(key.into()))?;
        decode::item_ttl("PTTL", value)
    }

    /// Set the TTL of an existing key of any kind. Returns whether the key exists.
    /// (`PEXPIRE`)
    pub fn update_ttl(&self, key: impl Into<Data>, ttl: Duration) -> Result<bool, DatabaseError> {
        self.expire(key.into(), ttl, ExpireCondition::Always)
    }

    /// Set the TTL only if it is longer than the current one. Returns whether it was set.
    /// A key without an expiry is never changed. (`PEXPIRE ... GT`)
    pub fn increase_ttl(&self, key: impl Into<Data>, ttl: Duration) -> Result<bool, DatabaseError> {
        self.expire(key.into(), ttl, ExpireCondition::Greater)
    }

    /// Set the TTL only if it is shorter than the current one, or the key has none. Returns
    /// whether it was set. (`PEXPIRE ... LT`)
    pub fn decrease_ttl(&self, key: impl Into<Data>, ttl: Duration) -> Result<bool, DatabaseError> {
        self.expire(key.into(), ttl, ExpireCondition::Less)
    }

    fn expire(
        &self,
        key: Data,
        ttl: Duration,
        condition: ExpireCondition,
    ) -> Result<bool, DatabaseError> {
        let command = commands::update_ttl(key, ttl, condition)?;
        decode::flag("PEXPIRE", self.execute(command)?)
    }

    /// Whether the key exists. (`EXISTS`)
    pub fn key_exists(&self, key: impl Into<Data>) -> Result<bool, DatabaseError> {
        let value = self.execute(commands::key_exists(key.into()))?;
        Ok(decode::count("EXISTS", value)? > 0)
    }

    /// Delete every key in the database. (`FLUSHDB`)
    pub fn flush(&self) -> Result<(), DatabaseError> {
        decode::ok("FLUSHDB", self.execute(commands::flush())?)
    }
}
