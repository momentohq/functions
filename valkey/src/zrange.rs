use std::ops::RangeBounds;

use momento_functions_bytes::Data;

use crate::{CommandBuilder, range_bounds};

/// Which members of a sorted set to read, for [`Client::zrange`](crate::Client::zrange).
///
/// ```rust
/// use momento_functions_valkey::ZRange;
///
/// // The ten highest scores
/// let top = ZRange::by_rank(0, 9).rev();
/// // The first 20 members scoring at least 100
/// let passed = ZRange::by_score(100.0..).limit(0, 20);
/// ```
#[derive(Debug)]
pub struct ZRange {
    by: Option<&'static str>,
    bounds: [Data; 2],
    rev: bool,
    limit: Option<(u64, u64)>,
}

impl ZRange {
    /// Members by position, from `start` to `stop` with both included. The lowest score
    /// is at 0, and negative positions count back from the end, so -1 is the last member.
    pub fn by_rank(start: i64, stop: i64) -> Self {
        Self::new(None, [start.to_string().into(), stop.to_string().into()])
    }

    /// Members whose score is in this range.
    pub fn by_score(scores: impl RangeBounds<f64>) -> Self {
        Self::new(Some("BYSCORE"), range_bounds::scores(scores))
    }

    /// Members that fall in this range in byte order. This is only meaningful when every
    /// member of the sorted set has the same score.
    pub fn by_lex<M: AsRef<[u8]>>(members: impl RangeBounds<M>) -> Self {
        Self::new(Some("BYLEX"), range_bounds::members(members))
    }

    fn new(by: Option<&'static str>, bounds: [Data; 2]) -> Self {
        Self {
            by,
            bounds,
            rev: false,
            limit: None,
        }
    }

    /// Go from the highest to the lowest. Positions count from the highest too.
    pub fn rev(mut self) -> Self {
        self.rev = true;
        self
    }

    /// Skip `offset` members of the range, then read up to `count`.
    ///
    /// Valkey refuses this with [`ZRange::by_rank`], where the positions already say it.
    pub fn limit(mut self, offset: u64, count: u64) -> Self {
        self.limit = Some((offset, count));
        self
    }

    pub(crate) fn append_to(self, command: CommandBuilder) -> CommandBuilder {
        let [low, high] = self.bounds;
        // Valkey wants the end it starts reading from first, except for positions, which
        // it counts from that end.
        let bounds = if self.rev && self.by.is_some() {
            [high, low]
        } else {
            [low, high]
        };
        let command = command
            .with_all(bounds)
            .with_all(self.by)
            .with_all(self.rev.then_some("REV"));
        match self.limit {
            Some((offset, count)) => command
                .with("LIMIT")
                .with(offset.to_string())
                .with(count.to_string()),
            None => command,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    fn words(range: ZRange) -> String {
        range.append_to(Command::builder("ZRANGE")).words()
    }

    #[test]
    fn forward_ranges() {
        assert_eq!(words(ZRange::by_rank(0, -1)), "ZRANGE 0 -1");
        assert_eq!(
            words(ZRange::by_score(1.0..5.0).limit(2, 3)),
            "ZRANGE 1.0 (5.0 BYSCORE LIMIT 2 3"
        );
        assert_eq!(words(ZRange::by_lex("a"..)), "ZRANGE [a + BYLEX");
    }

    #[test]
    fn reversing_swaps_bounds_but_not_positions() {
        assert_eq!(words(ZRange::by_rank(0, 9).rev()), "ZRANGE 0 9 REV");
        assert_eq!(
            words(ZRange::by_score(1.0..5.0).rev()),
            "ZRANGE (5.0 1.0 BYSCORE REV"
        );
        assert_eq!(words(ZRange::by_lex("a"..).rev()), "ZRANGE + [a BYLEX REV");
    }
}
