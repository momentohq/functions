//! Rust ranges as the bounds of a sorted set range.

use std::ops::{Bound, RangeBounds};

use momento_functions_bytes::Data;

/// The lowest and highest score.
pub(crate) fn scores(range: impl RangeBounds<f64>) -> [Data; 2] {
    // Debug prints a large number as 1e300 and not as 301 digits.
    let bound = |bound: Bound<&f64>, unbounded: &str| match bound {
        Bound::Included(score) => format!("{score:?}").into(),
        Bound::Excluded(score) => format!("({score:?}").into(),
        Bound::Unbounded => unbounded.into(),
    };
    [
        bound(range.start_bound(), "-inf"),
        bound(range.end_bound(), "+inf"),
    ]
}

/// The first and last member, in byte order.
pub(crate) fn members<M: AsRef<[u8]>>(range: impl RangeBounds<M>) -> [Data; 2] {
    let bound = |bound: Bound<&M>, unbounded: &str| match bound {
        Bound::Included(member) => [b"[", member.as_ref()].concat().into(),
        Bound::Excluded(member) => [b"(", member.as_ref()].concat().into(),
        Bound::Unbounded => unbounded.into(),
    };
    [
        bound(range.start_bound(), "-"),
        bound(range.end_bound(), "+"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    fn words(bounds: [Data; 2]) -> String {
        Command::builder("RANGE").with_all(bounds).words()
    }

    #[test]
    fn score_ranges() {
        assert_eq!(words(scores(1.0..=2.5)), "RANGE 1.0 2.5");
        assert_eq!(words(scores(1.0..2.5)), "RANGE 1.0 (2.5");
        assert_eq!(words(scores(..)), "RANGE -inf +inf");
        assert_eq!(words(scores(f64::NEG_INFINITY..1e300)), "RANGE -inf (1e300");
        assert_eq!(
            words(scores((Bound::Excluded(1.0), Bound::Unbounded))),
            "RANGE (1.0 +inf"
        );
    }

    #[test]
    fn member_ranges() {
        assert_eq!(words(members("a".."c")), "RANGE [a (c");
        assert_eq!(words(members("a"..)), "RANGE [a +");
        assert_eq!(words(members(..="c".to_string())), "RANGE - [c");
    }
}
