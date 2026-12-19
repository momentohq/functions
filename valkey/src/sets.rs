use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{Client, Command, CommandError, reply};

/// # Sets
impl Client {
    /// `SADD`: add members. Returns how many are new.
    pub fn sadd<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("SADD", key).with_values(members)?)?)
    }

    /// `SREM`: remove members. Returns how many were there.
    pub fn srem<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("SREM", key).with_values(members)?)?)
    }

    /// `SISMEMBER`: whether the set has this member.
    pub fn sismember<V: Encode>(
        &self,
        key: impl Into<Data>,
        member: V,
    ) -> Result<bool, CommandError<V::Error>> {
        reply::flag(self.command(Command::keyed("SISMEMBER", key).with_value(member)?)?)
    }

    /// `SMISMEMBER`: whether the set has each of these members, in the order you gave them.
    pub fn smismember<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = V>,
    ) -> Result<Vec<bool>, CommandError<V::Error>> {
        let command = Command::keyed("SMISMEMBER", key).with_values(members)?;
        reply::list(self.command(command)?, reply::flag)
    }

    /// `SMEMBERS`: every member, in no particular order.
    pub fn smembers<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        reply::list(
            self.command(Command::keyed("SMEMBERS", key))?,
            reply::required,
        )
    }

    /// `SCARD`: how many members there are.
    pub fn scard(&self, key: impl Into<Data>) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("SCARD", key))?)
    }

    /// `SPOP`: take a member at random.
    pub fn spop<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("SPOP", key))?)
    }

    /// `SPOP`: take up to `count` members at random.
    pub fn spop_many<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: u64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("SPOP", key).with(count.to_string());
        reply::list(self.command(command)?, reply::required)
    }

    /// `SRANDMEMBER`: up to `count` different members, at random. A negative `count` gives
    /// exactly that many, possibly with repeats.
    pub fn srandmember<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: i64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("SRANDMEMBER", key).with(count.to_string());
        reply::list(self.command(command)?, reply::required)
    }
}
