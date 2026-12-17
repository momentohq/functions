use momento_functions_bytes::Data;

use super::{Database, DatabaseError, ScoreBound, SortedSetOrder, commands, decode};

/// Sorted sets.
impl Database {
    /// Add or re-score one member. Returns how many members were new. (`ZADD`)
    pub fn sorted_set_put_element(
        &self,
        sorted_set: impl Into<Data>,
        member: impl Into<Data>,
        score: f64,
    ) -> Result<u64, DatabaseError> {
        self.sorted_set_put_elements(sorted_set, [(member, score)])
    }

    /// Add or re-score several members. Returns how many members were new. (`ZADD`)
    pub fn sorted_set_put_elements<TMember: Into<Data>>(
        &self,
        sorted_set: impl Into<Data>,
        elements: impl IntoIterator<Item = (TMember, f64)>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::sorted_set_put_elements(sorted_set.into(), elements)?;
        decode::count("ZADD", self.execute(command)?)
    }

    /// Add `amount` to a member's score, adding the member at `amount` if it isn't there.
    /// Returns the new score. (`ZINCRBY`)
    pub fn sorted_set_increment_score(
        &self,
        sorted_set: impl Into<Data>,
        member: impl Into<Data>,
        amount: f64,
    ) -> Result<f64, DatabaseError> {
        let command =
            commands::sorted_set_increment_score(sorted_set.into(), member.into(), amount)?;
        decode::score("ZINCRBY", self.execute(command)?)
    }

    /// A member's score, or `None` if it isn't there. (`ZSCORE`)
    pub fn sorted_set_get_score(
        &self,
        sorted_set: impl Into<Data>,
        member: impl Into<Data>,
    ) -> Result<Option<f64>, DatabaseError> {
        let value = self.execute(commands::sorted_set_get_score(
            sorted_set.into(),
            member.into(),
        ))?;
        decode::optional_score("ZSCORE", value)
    }

    /// Several members' scores, `None` for each one that isn't there. (`ZMSCORE`)
    pub fn sorted_set_get_scores<TMember: Into<Data>>(
        &self,
        sorted_set: impl Into<Data>,
        members: impl IntoIterator<Item = TMember>,
    ) -> Result<Vec<Option<f64>>, DatabaseError> {
        let command = commands::sorted_set_get_scores(sorted_set.into(), members)?;
        decode::optional_score_list("ZMSCORE", self.execute(command)?)
    }

    /// A member's zero-based rank, or `None` if it isn't there. (`ZRANK`, `ZREVRANK`)
    pub fn sorted_set_get_rank(
        &self,
        sorted_set: impl Into<Data>,
        member: impl Into<Data>,
        order: SortedSetOrder,
    ) -> Result<Option<u64>, DatabaseError> {
        let command = commands::sorted_set_get_rank(sorted_set.into(), member.into(), order);
        let name = match order {
            SortedSetOrder::Ascending => "ZRANK",
            SortedSetOrder::Descending => "ZREVRANK",
        };
        decode::optional_count(name, self.execute(command)?)
    }

    /// Members with their scores, by rank from `start` up to, not including, `end`. `None` for
    /// either means the respective end of the set. A missing set gives an empty `Vec`.
    /// (`ZRANGE`)
    pub fn sorted_set_fetch_by_rank(
        &self,
        sorted_set: impl Into<Data>,
        start: Option<i64>,
        end: Option<i64>,
        order: SortedSetOrder,
    ) -> Result<Vec<(Vec<u8>, f64)>, DatabaseError> {
        match commands::sorted_set_fetch_by_rank(sorted_set.into(), start, end, order) {
            Some(command) => decode::scored_members("ZRANGE", self.execute(command)?),
            None => Ok(Vec::new()),
        }
    }

    /// Members with their scores, for scores between `min` and `max`. `offset` and `count`
    /// page through the result. A missing set gives an empty `Vec`. (`ZRANGE ... BYSCORE`)
    pub fn sorted_set_fetch_by_score(
        &self,
        sorted_set: impl Into<Data>,
        min: ScoreBound,
        max: ScoreBound,
        order: SortedSetOrder,
        offset: Option<u32>,
        count: Option<u32>,
    ) -> Result<Vec<(Vec<u8>, f64)>, DatabaseError> {
        let command =
            commands::sorted_set_fetch_by_score(sorted_set.into(), min, max, order, offset, count)?;
        decode::scored_members("ZRANGE", self.execute(command)?)
    }

    /// Remove one member. Returns how many were present. (`ZREM`)
    pub fn sorted_set_remove_element(
        &self,
        sorted_set: impl Into<Data>,
        member: impl Into<Data>,
    ) -> Result<u64, DatabaseError> {
        self.sorted_set_remove_elements(sorted_set, [member.into()])
    }

    /// Remove several members. Returns how many were present. (`ZREM`)
    pub fn sorted_set_remove_elements<TMember: Into<Data>>(
        &self,
        sorted_set: impl Into<Data>,
        members: impl IntoIterator<Item = TMember>,
    ) -> Result<u64, DatabaseError> {
        let command = commands::sorted_set_remove_elements(sorted_set.into(), members)?;
        decode::count("ZREM", self.execute(command)?)
    }

    /// How many members the sorted set has. Zero if it doesn't exist. (`ZCARD`)
    pub fn sorted_set_length(&self, sorted_set: impl Into<Data>) -> Result<u64, DatabaseError> {
        let value = self.execute(commands::sorted_set_length(sorted_set.into()))?;
        decode::count("ZCARD", value)
    }

    /// How many members have a score between `min` and `max`. (`ZCOUNT`)
    pub fn sorted_set_length_by_score(
        &self,
        sorted_set: impl Into<Data>,
        min: ScoreBound,
        max: ScoreBound,
    ) -> Result<u64, DatabaseError> {
        let command = commands::sorted_set_length_by_score(sorted_set.into(), min, max)?;
        decode::count("ZCOUNT", self.execute(command)?)
    }
}
