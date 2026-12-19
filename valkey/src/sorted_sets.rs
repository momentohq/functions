use std::ops::RangeBounds;

use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

use crate::{Client, Command, CommandError, ZAddOptions, ZRange, range_bounds, reply};

/// # Sorted sets
///
/// Members are ordered by score, lowest first, and by their bytes where scores are equal.
/// Ranks start at 0.
impl Client {
    /// `ZADD`: add members, or change the scores of existing ones. Returns how many are new.
    ///
    /// ```rust,no_run
    /// use momento_functions_valkey::{ZAddOptions, ZRange};
    ///
    /// # fn f(client: momento_functions_valkey::Client) -> Result<(), Box<dyn std::error::Error>> {
    /// let best_score_only = ZAddOptions::new().if_greater();
    /// client.zadd("leaderboard", [("ada", 310.0), ("grace", 295.5)], best_score_only)?;
    ///
    /// let top: Vec<(String, f64)> =
    ///     client.zrange_with_scores("leaderboard", ZRange::by_rank(0, 9).rev())?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn zadd<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = (V, f64)>,
        options: ZAddOptions,
    ) -> Result<u64, CommandError<V::Error>> {
        let command = members.into_iter().try_fold(
            options.append_to(Command::keyed("ZADD", key)),
            |command, (member, score)| command.with(format!("{score:?}")).with_value(member),
        )?;
        reply::count(self.command(command)?)
    }

    /// `ZINCRBY`: add to a member's score, starting from 0. Returns the new score.
    pub fn zincrby<V: Encode>(
        &self,
        key: impl Into<Data>,
        member: V,
        by: f64,
    ) -> Result<f64, CommandError<V::Error>> {
        let command = Command::keyed("ZINCRBY", key)
            .with(format!("{by:?}"))
            .with_value(member)?;
        reply::float(self.command(command)?)
    }

    /// `ZREM`: remove members. Returns how many were there.
    pub fn zrem<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = V>,
    ) -> Result<u64, CommandError<V::Error>> {
        reply::count(self.command(Command::keyed("ZREM", key).with_values(members)?)?)
    }

    /// `ZSCORE`: a member's score, or `None` if it is not there.
    pub fn zscore<V: Encode>(
        &self,
        key: impl Into<Data>,
        member: V,
    ) -> Result<Option<f64>, CommandError<V::Error>> {
        reply::optional_float(self.command(Command::keyed("ZSCORE", key).with_value(member)?)?)
    }

    /// `ZMSCORE`: the scores of several members, in the order you gave them.
    pub fn zmscore<V: Encode>(
        &self,
        key: impl Into<Data>,
        members: impl IntoIterator<Item = V>,
    ) -> Result<Vec<Option<f64>>, CommandError<V::Error>> {
        let command = Command::keyed("ZMSCORE", key).with_values(members)?;
        reply::list(self.command(command)?, reply::optional_float)
    }

    /// `ZRANK`: a member's rank from the lowest score, or `None` if it is not there.
    pub fn zrank<V: Encode>(
        &self,
        key: impl Into<Data>,
        member: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        reply::optional_count(self.command(Command::keyed("ZRANK", key).with_value(member)?)?)
    }

    /// `ZREVRANK`: a member's rank from the highest score, or `None` if it is not there.
    pub fn zrevrank<V: Encode>(
        &self,
        key: impl Into<Data>,
        member: V,
    ) -> Result<Option<u64>, CommandError<V::Error>> {
        reply::optional_count(self.command(Command::keyed("ZREVRANK", key).with_value(member)?)?)
    }

    /// `ZRANGE`: the members in a range.
    pub fn zrange<T: Extract>(
        &self,
        key: impl Into<Data>,
        range: ZRange,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = range.append_to(Command::keyed("ZRANGE", key));
        reply::list(self.command(command)?, reply::required)
    }

    /// `ZRANGE ... WITHSCORES`: the members in a range, and their scores. Valkey refuses
    /// this for [`ZRange::by_lex`].
    pub fn zrange_with_scores<T: Extract>(
        &self,
        key: impl Into<Data>,
        range: ZRange,
    ) -> Result<Vec<(T, f64)>, CommandError<T::Error>> {
        let command = range
            .append_to(Command::keyed("ZRANGE", key))
            .with("WITHSCORES");
        reply::scored(self.command(command)?)
    }

    /// `ZPOPMIN`: take the member with the lowest score.
    pub fn zpopmin<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<(T, f64)>, CommandError<T::Error>> {
        Ok(reply::scored(self.command(Command::keyed("ZPOPMIN", key))?)?.pop())
    }

    /// `ZPOPMIN`: take up to `count` members with the lowest scores, lowest first.
    pub fn zpopmin_many<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: u64,
    ) -> Result<Vec<(T, f64)>, CommandError<T::Error>> {
        reply::scored(self.command(Command::keyed("ZPOPMIN", key).with(count.to_string()))?)
    }

    /// `ZPOPMAX`: take the member with the highest score.
    pub fn zpopmax<T: Extract>(
        &self,
        key: impl Into<Data>,
    ) -> Result<Option<(T, f64)>, CommandError<T::Error>> {
        Ok(reply::scored(self.command(Command::keyed("ZPOPMAX", key))?)?.pop())
    }

    /// `ZPOPMAX`: take up to `count` members with the highest scores, highest first.
    pub fn zpopmax_many<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: u64,
    ) -> Result<Vec<(T, f64)>, CommandError<T::Error>> {
        reply::scored(self.command(Command::keyed("ZPOPMAX", key).with(count.to_string()))?)
    }

    /// `ZRANDMEMBER`: up to `count` different members, at random. A negative `count` gives
    /// exactly that many, possibly with repeats.
    pub fn zrandmember<T: Extract>(
        &self,
        key: impl Into<Data>,
        count: i64,
    ) -> Result<Vec<T>, CommandError<T::Error>> {
        let command = Command::keyed("ZRANDMEMBER", key).with(count.to_string());
        reply::list(self.command(command)?, reply::required)
    }

    /// `ZCARD`: how many members there are.
    pub fn zcard(&self, key: impl Into<Data>) -> Result<u64, CommandError> {
        reply::count(self.command(Command::keyed("ZCARD", key))?)
    }

    /// `ZCOUNT`: how many members have a score in this range.
    ///
    /// ```rust,no_run
    /// # fn f(client: momento_functions_valkey::Client) -> Result<(), Box<dyn std::error::Error>> {
    /// let passed = client.zcount("exam", 60.0..)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn zcount(
        &self,
        key: impl Into<Data>,
        scores: impl RangeBounds<f64>,
    ) -> Result<u64, CommandError> {
        let command = Command::keyed("ZCOUNT", key).with_all(range_bounds::scores(scores));
        reply::count(self.command(command)?)
    }

    /// `ZLEXCOUNT`: how many members fall in this range in byte order. This is only
    /// meaningful when every member has the same score.
    pub fn zlexcount<M: AsRef<[u8]>>(
        &self,
        key: impl Into<Data>,
        members: impl RangeBounds<M>,
    ) -> Result<u64, CommandError> {
        let command = Command::keyed("ZLEXCOUNT", key).with_all(range_bounds::members(members));
        reply::count(self.command(command)?)
    }

    /// `ZREMRANGEBYRANK`: remove the members from rank `start` to `stop` with both included.
    /// Negative ranks count back from the highest score. Returns how many were removed.
    pub fn zremrangebyrank(
        &self,
        key: impl Into<Data>,
        start: i64,
        stop: i64,
    ) -> Result<u64, CommandError> {
        let command = Command::keyed("ZREMRANGEBYRANK", key)
            .with(start.to_string())
            .with(stop.to_string());
        reply::count(self.command(command)?)
    }

    /// `ZREMRANGEBYSCORE`: remove the members with a score in this range. Returns how many
    /// were removed.
    pub fn zremrangebyscore(
        &self,
        key: impl Into<Data>,
        scores: impl RangeBounds<f64>,
    ) -> Result<u64, CommandError> {
        let command =
            Command::keyed("ZREMRANGEBYSCORE", key).with_all(range_bounds::scores(scores));
        reply::count(self.command(command)?)
    }

    /// `ZREMRANGEBYLEX`: remove the members that fall in this range in byte order. This is
    /// only meaningful when every member has the same score. Returns how many were removed.
    pub fn zremrangebylex<M: AsRef<[u8]>>(
        &self,
        key: impl Into<Data>,
        members: impl RangeBounds<M>,
    ) -> Result<u64, CommandError> {
        let command =
            Command::keyed("ZREMRANGEBYLEX", key).with_all(range_bounds::members(members));
        reply::count(self.command(command)?)
    }
}
