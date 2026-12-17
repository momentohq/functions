use momento_functions_bytes::{Data, encoding::Encode};

use super::{
    Database, DatabaseError,
    commands::{self, ListEnd},
    decode, encode,
};

/// Lists. Indexes follow Momento: the start is inclusive, the end is exclusive, and negative
/// indexes count from the back.
impl Database {
    /// Add a value to the front. Returns the new length. (`LPUSH`)
    pub fn list_push_front<TValue: Encode>(
        &self,
        list: impl Into<Data>,
        value: TValue,
    ) -> Result<u64, DatabaseError> {
        let command = commands::list_push(list.into(), encode(value)?, ListEnd::Front);
        decode::count("LPUSH", self.execute(command)?)
    }

    /// Add a value to the back. Returns the new length. (`RPUSH`)
    pub fn list_push_back<TValue: Encode>(
        &self,
        list: impl Into<Data>,
        value: TValue,
    ) -> Result<u64, DatabaseError> {
        let command = commands::list_push(list.into(), encode(value)?, ListEnd::Back);
        decode::count("RPUSH", self.execute(command)?)
    }

    /// Add values to the front, keeping them in the order given. Returns the new length.
    /// (`LPUSH`)
    pub fn list_concatenate_front<TValue: Into<Data>>(
        &self,
        list: impl Into<Data>,
        values: impl IntoIterator<Item = TValue>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::list_concatenate(list.into(), values, ListEnd::Front)?;
        decode::count("LPUSH", self.execute(command)?)
    }

    /// Add values to the back, keeping them in the order given. Returns the new length.
    /// (`RPUSH`)
    pub fn list_concatenate_back<TValue: Into<Data>>(
        &self,
        list: impl Into<Data>,
        values: impl IntoIterator<Item = TValue>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::list_concatenate(list.into(), values, ListEnd::Back)?;
        decode::count("RPUSH", self.execute(command)?)
    }

    /// Remove and return the first value. (`LPOP`)
    pub fn list_pop_front(&self, list: impl Into<Data>) -> Result<Option<Vec<u8>>, DatabaseError> {
        let value = self.execute(commands::list_pop(list.into(), ListEnd::Front))?;
        decode::optional_data("LPOP", value)?
            .map(decode::bytes)
            .transpose()
    }

    /// Remove and return the last value. (`RPOP`)
    pub fn list_pop_back(&self, list: impl Into<Data>) -> Result<Option<Vec<u8>>, DatabaseError> {
        let value = self.execute(commands::list_pop(list.into(), ListEnd::Back))?;
        decode::optional_data("RPOP", value)?
            .map(decode::bytes)
            .transpose()
    }

    /// The values from `start` up to, not including, `end`. `None` for either means the
    /// respective end of the list. A missing list gives an empty `Vec`. (`LRANGE`)
    pub fn list_fetch(
        &self,
        list: impl Into<Data>,
        start: Option<i64>,
        end: Option<i64>,
    ) -> Result<Vec<Vec<u8>>, DatabaseError> {
        match commands::list_fetch(list.into(), start, end) {
            Some(command) => decode::data_list("LRANGE", self.execute(command)?),
            None => Ok(Vec::new()),
        }
    }

    /// How many values the list has. Zero if it doesn't exist. (`LLEN`)
    pub fn list_length(&self, list: impl Into<Data>) -> Result<u64, DatabaseError> {
        let value = self.execute(commands::list_length(list.into()))?;
        decode::count("LLEN", value)
    }

    /// Remove every occurrence of a value. Returns how many were removed. (`LREM`)
    pub fn list_remove_value<TValue: Encode>(
        &self,
        list: impl Into<Data>,
        value: TValue,
    ) -> Result<u64, DatabaseError> {
        let command = commands::list_remove_value(list.into(), encode(value)?);
        decode::count("LREM", self.execute(command)?)
    }

    /// Keep only the values from `start` up to, not including, `end`. An empty range deletes
    /// the list. (`LTRIM`)
    pub fn list_retain(
        &self,
        list: impl Into<Data>,
        start: Option<i64>,
        end: Option<i64>,
    ) -> Result<(), DatabaseError> {
        let command = commands::list_retain(list.into(), start, end);
        decode::ok("LTRIM", self.execute(command)?)
    }
}
