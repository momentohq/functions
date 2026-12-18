use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{Client, Command, CommandError, reply};

/// # Lists
///
/// The left end of a list is its start, at position 0. Negative positions count back from
/// the right end, so -1 is the last element.
impl Client {
    /// `LPUSH`: add elements to the left end, one after another, so the last one you give
    /// ends up first. Returns the new length.
    pub fn lpush<V: Encode>(
        &self,
        key: impl Into<Data>,
        elements: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("LPUSH", key).with_values(elements)?)?)
    }

    /// `RPUSH`: add elements to the right end. Returns the new length.
    ///
    /// ```rust,no_run
    /// # fn f(client: momento_functions_valkey::Client) -> Result<(), Box<dyn std::error::Error>> {
    /// client.rpush("jobs", ["first", "second"])?;
    /// let job: Option<String> = client.lpop("jobs")?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn rpush<V: Encode>(
        &self,
        key: impl Into<Data>,
        elements: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("RPUSH", key).with_values(elements)?)?)
    }

    /// `LPUSHX`: like [`Client::lpush`], but does nothing if there is no list. Returns the
    /// new length, or 0 if there is no list.
    pub fn lpushx<V: Encode>(
        &self,
        key: impl Into<Data>,
        elements: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("LPUSHX", key).with_values(elements)?)?)
    }

    /// `RPUSHX`: like [`Client::rpush`], but does nothing if there is no list. Returns the
    /// new length, or 0 if there is no list.
    pub fn rpushx<V: Encode>(
        &self,
        key: impl Into<Data>,
        elements: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("RPUSHX", key).with_values(elements)?)?)
    }

    /// `LPOP`: take the element at the left end.
    pub fn lpop<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("LPOP", key))?)
    }

    /// `LPOP`: take up to `count` elements from the left end, leftmost first.
    pub fn lpop_many<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: u64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("LPOP", key).with(count.to_string());
        reply::list(self.command(command)?, reply::required)
    }

    /// `RPOP`: take the element at the right end.
    pub fn rpop<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("RPOP", key))?)
    }

    /// `RPOP`: take up to `count` elements from the right end, rightmost first.
    pub fn rpop_many<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: u64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("RPOP", key).with(count.to_string());
        reply::list(self.command(command)?, reply::required)
    }

    /// `LRANGE`: the elements from `start` to `stop` with both included, so 0 and -1 give
    /// the whole list.
    pub fn lrange<T: Extract>(
        &self,
        key: impl Into<Data>,
        start: i64,
        stop: i64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("LRANGE", key)
            .with(start.to_string())
            .with(stop.to_string());
        reply::list(self.command(command)?, reply::required)
    }

    /// `LTRIM`: keep only the elements from `start` to `stop` with both included.
    pub fn ltrim(&self, key: impl Into<Data>, start: i64, stop: i64) -> Result<(), CommandError> {
        let command = Command::keyed("LTRIM", key)
            .with(start.to_string())
            .with(stop.to_string());
        reply::ok(self.command(command)?)
    }

    /// `LINDEX`: the element at a position, or `None` if the list does not reach it.
    pub fn lindex<T: Extract>(
        &self,
        key: impl Into<Data>,
        index: i64,
    ) -> Result<Option<T>, CommandError<T::Error>> {
        reply::optional(self.command(Command::keyed("LINDEX", key).with(index.to_string()))?)
    }

    /// `LSET`: replace the element at a position. It is an error if the list does not
    /// reach it.
    pub fn lset<V: Encode>(
        &self,
        key: impl Into<Data>,
        index: i64,
        element: V,
    ) -> Result<(), CommandError<V::Error>> {
        let command = Command::keyed("LSET", key)
            .with(index.to_string())
            .with_value(element)?;
        reply::ok(self.command(command)?)
    }

    /// `LINSERT ... BEFORE`: add an element to the left of the first one equal to `pivot`.
    /// Returns the new length, or `None` if nothing equals `pivot`.
    pub fn linsert_before<V: Encode>(
        &self,
        key: impl Into<Data>,
        pivot: V,
        element: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        self.linsert(key, "BEFORE", pivot, element)
    }

    /// `LINSERT ... AFTER`: add an element to the right of the first one equal to `pivot`.
    /// Returns the new length, or `None` if nothing equals `pivot`.
    pub fn linsert_after<V: Encode>(
        &self,
        key: impl Into<Data>,
        pivot: V,
        element: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        self.linsert(key, "AFTER", pivot, element)
    }

    fn linsert<V: Encode>(
        &self,
        key: impl Into<Data>,
        side: &str,
        pivot: V,
        element: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        let command = Command::keyed("LINSERT", key)
            .with(side)
            .with_values([pivot, element])?;
        // A missing list is 0 and a missing pivot is -1. Either way nothing was inserted.
        let length = reply::optional_count(self.command(command)?)?;
        Ok(length.filter(|length| *length > 0))
    }

    /// `LPOS`: the position of the first element equal to this one.
    pub fn lpos<V: Encode>(
        &self,
        key: impl Into<Data>,
        element: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        reply::optional_count(self.command(Command::keyed("LPOS", key).with_value(element)?)?)
    }

    /// `LREM`: remove up to `count` elements equal to this one, from the left end, or from
    /// the right end if `count` is negative. 0 removes them all. Returns how many were
    /// removed.
    pub fn lrem<V: Encode>(
        &self,
        key: impl Into<Data>,
        count: i64,
        element: V,
    ) -> Result<u64, CommandError<V::Error>> {
        let command = Command::keyed("LREM", key)
            .with(count.to_string())
            .with_value(element)?;
        reply::count(self.command(command)?)
    }

    /// `LLEN`: how many elements there are.
    pub fn llen(&self, key: impl Into<Data>) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("LLEN", key))?)
    }
}
