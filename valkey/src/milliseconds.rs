//! Valkey's times are whole milliseconds.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Rounds up, so that a nonzero duration never becomes 0, which would expire the key now.
pub(crate) fn from_duration(duration: Duration) -> String {
    duration.as_nanos().div_ceil(1_000_000).to_string()
}

/// A time before 1970 is as expired as 1970 is.
pub(crate) fn from_time(time: SystemTime) -> String {
    from_duration(time.duration_since(UNIX_EPOCH).unwrap_or_default())
}

pub(crate) fn to_time(milliseconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(milliseconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_round_up() {
        assert_eq!(from_duration(Duration::ZERO), "0");
        assert_eq!(from_duration(Duration::from_nanos(1)), "1");
        assert_eq!(from_duration(Duration::from_micros(1_500)), "2");
        assert_eq!(from_duration(Duration::from_secs(60)), "60000");
    }

    #[test]
    fn times_are_since_the_epoch() {
        assert_eq!(from_time(to_time(1_234)), "1234");
        assert_eq!(from_time(UNIX_EPOCH - Duration::from_secs(1)), "0");
    }
}
