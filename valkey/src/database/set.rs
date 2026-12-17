use momento_functions_bytes::Data;

use super::{Database, DatabaseError, commands, decode};

/// Sets.
impl Database {
    /// Add one element. Returns how many were new. (`SADD`)
    pub fn set_add_element(
        &self,
        set: impl Into<Data>,
        element: impl Into<Data>,
    ) -> Result<u64, DatabaseError> {
        self.set_add_elements(set, [element.into()])
    }

    /// Add several elements. Returns how many were new. (`SADD`)
    pub fn set_add_elements<TElement: Into<Data>>(
        &self,
        set: impl Into<Data>,
        elements: impl IntoIterator<Item = TElement>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::set_add_elements(set.into(), elements)?;
        decode::count("SADD", self.execute(command)?)
    }

    /// Remove one element. Returns how many were present. (`SREM`)
    pub fn set_remove_element(
        &self,
        set: impl Into<Data>,
        element: impl Into<Data>,
    ) -> Result<u64, DatabaseError> {
        self.set_remove_elements(set, [element.into()])
    }

    /// Remove several elements. Returns how many were present. (`SREM`)
    pub fn set_remove_elements<TElement: Into<Data>>(
        &self,
        set: impl Into<Data>,
        elements: impl IntoIterator<Item = TElement>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::set_remove_elements(set.into(), elements)?;
        decode::count("SREM", self.execute(command)?)
    }

    /// Every element, or `None` if the set doesn't exist. (`SMEMBERS`)
    pub fn set_fetch(&self, set: impl Into<Data>) -> Result<Option<Vec<Vec<u8>>>, DatabaseError> {
        let value = self.execute(commands::set_fetch(set.into()))?;
        let elements = decode::data_list("SMEMBERS", value)?;
        Ok((!elements.is_empty()).then_some(elements))
    }

    /// Whether the element is in the set. (`SISMEMBER`)
    pub fn set_contains_element(
        &self,
        set: impl Into<Data>,
        element: impl Into<Data>,
    ) -> Result<bool, DatabaseError> {
        let value = self.execute(commands::set_contains_element(set.into(), element.into()))?;
        decode::flag("SISMEMBER", value)
    }

    /// Whether each element is in the set, in the order given. (`SMISMEMBER`)
    pub fn set_contains_elements<TElement: Into<Data>>(
        &self,
        set: impl Into<Data>,
        elements: impl IntoIterator<Item = TElement>,
    ) -> Result<Vec<bool>, DatabaseError> {
        let command = commands::set_contains_elements(set.into(), elements)?;
        decode::flag_list("SMISMEMBER", self.execute(command)?)
    }

    /// How many elements the set has. Zero if it doesn't exist. (`SCARD`)
    pub fn set_length(&self, set: impl Into<Data>) -> Result<u64, DatabaseError> {
        let value = self.execute(commands::set_length(set.into()))?;
        decode::count("SCARD", value)
    }

    /// Remove and return up to `count` random elements. (`SPOP`)
    pub fn set_pop(&self, set: impl Into<Data>, count: u32) -> Result<Vec<Vec<u8>>, DatabaseError> {
        let value = self.execute(commands::set_pop(set.into(), count))?;
        decode::data_list("SPOP", value)
    }

    /// Return up to `limit` distinct random elements without removing them. (`SRANDMEMBER`)
    pub fn set_sample(
        &self,
        set: impl Into<Data>,
        limit: u32,
    ) -> Result<Vec<Vec<u8>>, DatabaseError> {
        let value = self.execute(commands::set_sample(set.into(), limit))?;
        decode::data_list("SRANDMEMBER", value)
    }
}
