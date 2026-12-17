use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use super::{Database, DatabaseError, DictionaryFields, commands, decode, encode, extract};

/// Dictionaries, stored as Valkey hashes.
impl Database {
    /// Every field and value, or `None` if the dictionary doesn't exist. (`HGETALL`)
    pub fn dictionary_fetch(
        &self,
        dictionary: impl Into<Data>,
    ) -> Result<Option<DictionaryFields>, DatabaseError> {
        let value = self.execute(commands::dictionary_fetch(dictionary.into()))?;
        let fields = decode::field_map("HGETALL", value)?;
        Ok((!fields.is_empty()).then_some(fields))
    }

    /// The value of one field, or `None` if it isn't there. (`HGET`)
    pub fn dictionary_get_field<TValue: Extract>(
        &self,
        dictionary: impl Into<Data>,
        field: impl Into<Data>,
    ) -> Result<Option<TValue>, DatabaseError> {
        let value = self.execute(commands::dictionary_get_field(
            dictionary.into(),
            field.into(),
        ))?;
        decode::optional_data("HGET", value)?
            .map(extract)
            .transpose()
    }

    /// The values of several fields, `None` for each one that isn't there. (`HMGET`)
    pub fn dictionary_get_fields<TField: Into<Data>>(
        &self,
        dictionary: impl Into<Data>,
        fields: impl IntoIterator<Item = TField>,
    ) -> Result<Vec<Option<Vec<u8>>>, DatabaseError> {
        let command = commands::dictionary_get_fields(dictionary.into(), fields)?;
        decode::optional_data_list("HMGET", self.execute(command)?)?
            .into_iter()
            .map(|data| data.map(decode::bytes).transpose())
            .collect()
    }

    /// Set one field. (`HSET`)
    pub fn dictionary_set_field<TValue: Encode>(
        &self,
        dictionary: impl Into<Data>,
        field: impl Into<Data>,
        value: TValue,
    ) -> Result<(), DatabaseError> {
        self.dictionary_set_fields(dictionary, [(field.into(), encode(value)?)])
    }

    /// Set several fields at once. (`HSET`)
    pub fn dictionary_set_fields<TField: Into<Data>, TValue: Into<Data>>(
        &self,
        dictionary: impl Into<Data>,
        fields: impl IntoIterator<Item = (TField, TValue)>,
    ) -> Result<(), DatabaseError> {
        let command = commands::dictionary_set_fields(dictionary.into(), fields)?;
        decode::count("HSET", self.execute(command)?).map(drop)
    }

    /// Add `amount` to the integer in a field, creating it from zero. Returns the new value.
    /// (`HINCRBY`)
    pub fn dictionary_increment(
        &self,
        dictionary: impl Into<Data>,
        field: impl Into<Data>,
        amount: i64,
    ) -> Result<i64, DatabaseError> {
        let value = self.execute(commands::dictionary_increment(
            dictionary.into(),
            field.into(),
            amount,
        ))?;
        decode::integer("HINCRBY", value)
    }

    /// Remove one field. Returns whether it existed. (`HDEL`)
    pub fn dictionary_remove_field(
        &self,
        dictionary: impl Into<Data>,
        field: impl Into<Data>,
    ) -> Result<bool, DatabaseError> {
        Ok(self.dictionary_remove_fields(dictionary, [field.into()])? > 0)
    }

    /// Remove several fields. Returns how many existed. (`HDEL`)
    pub fn dictionary_remove_fields<TField: Into<Data>>(
        &self,
        dictionary: impl Into<Data>,
        fields: impl IntoIterator<Item = TField>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::dictionary_remove_fields(dictionary.into(), fields)?;
        decode::count("HDEL", self.execute(command)?)
    }

    /// How many fields the dictionary has. Zero if it doesn't exist. (`HLEN`)
    pub fn dictionary_length(&self, dictionary: impl Into<Data>) -> Result<u64, DatabaseError> {
        let value = self.execute(commands::dictionary_length(dictionary.into()))?;
        decode::count("HLEN", value)
    }
}
