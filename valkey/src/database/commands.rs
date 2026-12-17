//! Pure builders for the RESP commands behind [`Database`](super::Database).

use std::time::Duration;

use momento_functions_bytes::Data;

use super::{DatabaseError, ItemTtl, ScoreBound, SortedSetOrder};
use crate::Command;

fn text(value: impl ToString) -> Data {
    Data::from(value.to_string())
}

fn invalid(message: impl Into<String>) -> DatabaseError {
    DatabaseError::InvalidArgument(message.into())
}

/// The longest TTL accepted: 100 years. Valkey adds the TTL to the current time and refuses an
/// expiry that overflows, so an arbitrary `Duration` can't be passed through.
pub(crate) const MAX_TTL: Duration = Duration::from_secs(100 * 366 * 24 * 60 * 60);

/// Whole milliseconds as decimal text. Valkey rejects an expiry of zero, and a
/// shorter duration would silently round to it.
pub(crate) fn ttl_argument(ttl: Duration) -> Result<Data, DatabaseError> {
    if ttl > MAX_TTL {
        return Err(invalid("ttl must be at most 100 years"));
    }
    match ttl.as_millis() {
        0 => Err(invalid("ttl must be at least 1 millisecond")),
        millis => Ok(text(millis)),
    }
}

pub(crate) fn non_empty<TItem: Into<Data>>(
    what: &str,
    items: impl IntoIterator<Item = TItem>,
) -> Result<Vec<Data>, DatabaseError> {
    let items: Vec<Data> = items.into_iter().map(Into::into).collect();
    if items.is_empty() {
        return Err(invalid(format!("at least one {what} is required")));
    }
    Ok(items)
}

fn non_empty_pairs<TKey: Into<Data>, TValue: Into<Data>>(
    what: &str,
    pairs: impl IntoIterator<Item = (TKey, TValue)>,
) -> Result<Vec<(Data, Data)>, DatabaseError> {
    let pairs: Vec<_> = pairs
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    if pairs.is_empty() {
        return Err(invalid(format!("at least one {what} is required")));
    }
    Ok(pairs)
}

pub(crate) fn format_score(score: f64) -> Result<String, DatabaseError> {
    if score.is_nan() {
        Err(invalid("score must not be NaN"))
    } else if score == f64::INFINITY {
        Ok("+inf".to_string())
    } else if score == f64::NEG_INFINITY {
        Ok("-inf".to_string())
    } else {
        Ok(score.to_string())
    }
}

fn score_bound(bound: ScoreBound, unbounded: &str) -> Result<Data, DatabaseError> {
    Ok(match bound {
        ScoreBound::Unbounded => Data::from(unbounded),
        ScoreBound::Inclusive(score) => text(format_score(score)?),
        ScoreBound::Exclusive(score) => text(format!("({}", format_score(score)?)),
    })
}

/// Converts the exclusive end index of Momento ranges to the inclusive stop index of
/// Valkey ranges. `None` means the range is empty.
pub(crate) fn end_to_stop(end: Option<i64>) -> Option<i64> {
    match end {
        None => Some(-1),
        Some(0) => None,
        Some(end) => Some(end.saturating_sub(1)),
    }
}

pub(crate) enum SetCondition {
    Always,
    IfAbsent,
    IfPresent,
    IfEqual(Data),
}

pub(crate) fn get(key: Data) -> Command {
    Command::new("GET", [key])
}

pub(crate) fn set(
    key: Data,
    value: Data,
    ttl: Option<Duration>,
    condition: SetCondition,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![key, value];
    match condition {
        SetCondition::Always => {}
        SetCondition::IfAbsent => arguments.push(Data::from("NX")),
        SetCondition::IfPresent => arguments.push(Data::from("XX")),
        SetCondition::IfEqual(comparison) => {
            arguments.push(Data::from("IFEQ"));
            arguments.push(comparison);
        }
    }
    if let Some(ttl) = ttl {
        arguments.push(Data::from("PX"));
        arguments.push(ttl_argument(ttl)?);
    }
    Ok(Command::new("SET", arguments))
}

pub(crate) fn delete(key: Data) -> Command {
    Command::new("DEL", [key])
}

pub(crate) fn delete_if_equal(key: Data, comparison: Data) -> Command {
    Command::new("DELIFEQ", [key, comparison])
}

pub(crate) fn increment(key: Data, amount: i64) -> Command {
    Command::new("INCRBY", [key, text(amount)])
}

pub(crate) fn get_batch<TKey: Into<Data>>(
    keys: impl IntoIterator<Item = TKey>,
) -> Result<Command, DatabaseError> {
    Ok(Command::new("MGET", non_empty("key", keys)?))
}

pub(crate) fn set_batch<TKey: Into<Data>, TValue: Into<Data>>(
    items: impl IntoIterator<Item = (TKey, TValue)>,
) -> Result<Command, DatabaseError> {
    let arguments = non_empty_pairs("item", items)?
        .into_iter()
        .flat_map(|(key, value)| [key, value]);
    Ok(Command::new("MSET", arguments))
}

pub(crate) fn item_get_type(key: Data) -> Command {
    Command::new("TYPE", [key])
}

pub(crate) fn item_get_ttl(key: Data) -> Command {
    Command::new("PTTL", [key])
}

/// Which TTLs `PEXPIRE` may replace.
pub(crate) enum ExpireCondition {
    Always,
    /// Only when the new TTL is longer than the current one.
    Greater,
    /// Only when the new TTL is shorter than the current one.
    Less,
}

pub(crate) fn update_ttl(
    key: Data,
    ttl: Duration,
    condition: ExpireCondition,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![key, ttl_argument(ttl)?];
    match condition {
        ExpireCondition::Always => {}
        ExpireCondition::Greater => arguments.push(Data::from("GT")),
        ExpireCondition::Less => arguments.push(Data::from("LT")),
    }
    Ok(Command::new("PEXPIRE", arguments))
}

pub(crate) fn key_exists(key: Data) -> Command {
    Command::new("EXISTS", [key])
}

pub(crate) fn flush() -> Command {
    Command::new("FLUSHDB", std::iter::empty::<Data>())
}

pub(crate) fn dictionary_fetch(dictionary: Data) -> Command {
    Command::new("HGETALL", [dictionary])
}

pub(crate) fn dictionary_get_field(dictionary: Data, field: Data) -> Command {
    Command::new("HGET", [dictionary, field])
}

pub(crate) fn dictionary_get_fields<TField: Into<Data>>(
    dictionary: Data,
    fields: impl IntoIterator<Item = TField>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![dictionary];
    arguments.extend(non_empty("field", fields)?);
    Ok(Command::new("HMGET", arguments))
}

pub(crate) fn dictionary_set_fields<TField: Into<Data>, TValue: Into<Data>>(
    dictionary: Data,
    fields: impl IntoIterator<Item = (TField, TValue)>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![dictionary];
    for (field, value) in non_empty_pairs("field", fields)? {
        arguments.push(field);
        arguments.push(value);
    }
    Ok(Command::new("HSET", arguments))
}

pub(crate) fn dictionary_increment(dictionary: Data, field: Data, amount: i64) -> Command {
    Command::new("HINCRBY", [dictionary, field, text(amount)])
}

pub(crate) fn dictionary_remove_fields<TField: Into<Data>>(
    dictionary: Data,
    fields: impl IntoIterator<Item = TField>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![dictionary];
    arguments.extend(non_empty("field", fields)?);
    Ok(Command::new("HDEL", arguments))
}

pub(crate) fn dictionary_length(dictionary: Data) -> Command {
    Command::new("HLEN", [dictionary])
}

fn with_elements<TElement: Into<Data>>(
    command: &'static str,
    key: Data,
    elements: impl IntoIterator<Item = TElement>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![key];
    arguments.extend(non_empty("element", elements)?);
    Ok(Command::new(command, arguments))
}

pub(crate) fn set_add_elements<TElement: Into<Data>>(
    set: Data,
    elements: impl IntoIterator<Item = TElement>,
) -> Result<Command, DatabaseError> {
    with_elements("SADD", set, elements)
}

pub(crate) fn set_remove_elements<TElement: Into<Data>>(
    set: Data,
    elements: impl IntoIterator<Item = TElement>,
) -> Result<Command, DatabaseError> {
    with_elements("SREM", set, elements)
}

pub(crate) fn set_fetch(set: Data) -> Command {
    Command::new("SMEMBERS", [set])
}

pub(crate) fn set_contains_element(set: Data, element: Data) -> Command {
    Command::new("SISMEMBER", [set, element])
}

pub(crate) fn set_contains_elements<TElement: Into<Data>>(
    set: Data,
    elements: impl IntoIterator<Item = TElement>,
) -> Result<Command, DatabaseError> {
    with_elements("SMISMEMBER", set, elements)
}

pub(crate) fn set_length(set: Data) -> Command {
    Command::new("SCARD", [set])
}

pub(crate) fn set_pop(set: Data, count: u32) -> Command {
    Command::new("SPOP", [set, text(count)])
}

pub(crate) fn set_sample(set: Data, limit: u32) -> Command {
    Command::new("SRANDMEMBER", [set, text(limit)])
}

pub(crate) enum ListEnd {
    Front,
    Back,
}

pub(crate) fn list_push(list: Data, value: Data, end: ListEnd) -> Command {
    let name = match end {
        ListEnd::Front => "LPUSH",
        ListEnd::Back => "RPUSH",
    };
    Command::new(name, [list, value])
}

pub(crate) fn list_concatenate<TValue: Into<Data>>(
    list: Data,
    values: impl IntoIterator<Item = TValue>,
    end: ListEnd,
) -> Result<Command, DatabaseError> {
    let mut values = non_empty("value", values)?;
    let name = match end {
        ListEnd::Back => "RPUSH",
        // LPUSH pushes one value at a time, so the last argument ends up first.
        // Reversing keeps the values in the order they were given.
        ListEnd::Front => {
            values.reverse();
            "LPUSH"
        }
    };
    let mut arguments = vec![list];
    arguments.extend(values);
    Ok(Command::new(name, arguments))
}

pub(crate) fn list_pop(list: Data, end: ListEnd) -> Command {
    let name = match end {
        ListEnd::Front => "LPOP",
        ListEnd::Back => "RPOP",
    };
    Command::new(name, [list])
}

/// `None` when the range is empty, so no command is needed.
pub(crate) fn list_fetch(list: Data, start: Option<i64>, end: Option<i64>) -> Option<Command> {
    let stop = end_to_stop(end)?;
    Some(Command::new(
        "LRANGE",
        [list, text(start.unwrap_or(0)), text(stop)],
    ))
}

pub(crate) fn list_length(list: Data) -> Command {
    Command::new("LLEN", [list])
}

pub(crate) fn list_remove_value(list: Data, value: Data) -> Command {
    Command::new("LREM", [list, Data::from("0"), value])
}

pub(crate) fn list_retain(list: Data, start: Option<i64>, end: Option<i64>) -> Command {
    // `LTRIM key 1 0` is an empty range, which deletes the list.
    let (start, stop) = match end_to_stop(end) {
        Some(stop) => (start.unwrap_or(0), stop),
        None => (1, 0),
    };
    Command::new("LTRIM", [list, text(start), text(stop)])
}

pub(crate) fn sorted_set_put_elements<TMember: Into<Data>>(
    sorted_set: Data,
    elements: impl IntoIterator<Item = (TMember, f64)>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![sorted_set];
    let elements: Vec<_> = elements.into_iter().collect();
    if elements.is_empty() {
        return Err(invalid("at least one element is required"));
    }
    for (member, score) in elements {
        arguments.push(text(format_score(score)?));
        arguments.push(member.into());
    }
    Ok(Command::new("ZADD", arguments))
}

pub(crate) fn sorted_set_increment_score(
    sorted_set: Data,
    member: Data,
    amount: f64,
) -> Result<Command, DatabaseError> {
    Ok(Command::new(
        "ZINCRBY",
        [sorted_set, text(format_score(amount)?), member],
    ))
}

pub(crate) fn sorted_set_get_score(sorted_set: Data, member: Data) -> Command {
    Command::new("ZSCORE", [sorted_set, member])
}

pub(crate) fn sorted_set_get_scores<TMember: Into<Data>>(
    sorted_set: Data,
    members: impl IntoIterator<Item = TMember>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![sorted_set];
    arguments.extend(non_empty("member", members)?);
    Ok(Command::new("ZMSCORE", arguments))
}

pub(crate) fn sorted_set_get_rank(
    sorted_set: Data,
    member: Data,
    order: SortedSetOrder,
) -> Command {
    let name = match order {
        SortedSetOrder::Ascending => "ZRANK",
        SortedSetOrder::Descending => "ZREVRANK",
    };
    Command::new(name, [sorted_set, member])
}

/// `None` when the range is empty, so no command is needed.
pub(crate) fn sorted_set_fetch_by_rank(
    sorted_set: Data,
    start: Option<i64>,
    end: Option<i64>,
    order: SortedSetOrder,
) -> Option<Command> {
    let stop = end_to_stop(end)?;
    let mut arguments = vec![sorted_set, text(start.unwrap_or(0)), text(stop)];
    if order == SortedSetOrder::Descending {
        arguments.push(Data::from("REV"));
    }
    arguments.push(Data::from("WITHSCORES"));
    Some(Command::new("ZRANGE", arguments))
}

pub(crate) fn sorted_set_fetch_by_score(
    sorted_set: Data,
    min: ScoreBound,
    max: ScoreBound,
    order: SortedSetOrder,
    offset: Option<u32>,
    count: Option<u32>,
) -> Result<Command, DatabaseError> {
    let min = score_bound(min, "-inf")?;
    let max = score_bound(max, "+inf")?;
    // A reversed range reads from the high end, so the bounds swap places.
    let (first, second) = match order {
        SortedSetOrder::Ascending => (min, max),
        SortedSetOrder::Descending => (max, min),
    };
    let mut arguments = vec![sorted_set, first, second, Data::from("BYSCORE")];
    if order == SortedSetOrder::Descending {
        arguments.push(Data::from("REV"));
    }
    if offset.is_some() || count.is_some() {
        arguments.push(Data::from("LIMIT"));
        arguments.push(text(offset.unwrap_or(0)));
        arguments.push(text(count.map_or(-1, i64::from)));
    }
    arguments.push(Data::from("WITHSCORES"));
    Ok(Command::new("ZRANGE", arguments))
}

pub(crate) fn sorted_set_remove_elements<TMember: Into<Data>>(
    sorted_set: Data,
    members: impl IntoIterator<Item = TMember>,
) -> Result<Command, DatabaseError> {
    let mut arguments = vec![sorted_set];
    arguments.extend(non_empty("member", members)?);
    Ok(Command::new("ZREM", arguments))
}

pub(crate) fn sorted_set_length(sorted_set: Data) -> Command {
    Command::new("ZCARD", [sorted_set])
}

pub(crate) fn sorted_set_length_by_score(
    sorted_set: Data,
    min: ScoreBound,
    max: ScoreBound,
) -> Result<Command, DatabaseError> {
    Ok(Command::new(
        "ZCOUNT",
        [
            sorted_set,
            score_bound(min, "-inf")?,
            score_bound(max, "+inf")?,
        ],
    ))
}

impl ItemTtl {
    /// `PTTL` replies -2 for a missing key and -1 for a key without an expiry.
    pub(crate) fn from_millis(millis: i64) -> Option<Self> {
        match millis {
            -2 => Some(Self::Missing),
            -1 => Some(Self::NoExpiry),
            millis => u64::try_from(millis)
                .ok()
                .map(|millis| Self::ExpiresIn(Duration::from_millis(millis))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(command: Command) -> Vec<String> {
        let (name, arguments) = command.into_parts();
        std::iter::once(name)
            .chain(
                arguments
                    .into_iter()
                    .map(|argument| String::from_utf8_lossy(&argument.into_bytes()).into_owned()),
            )
            .collect()
    }

    fn built(command: Result<Command, DatabaseError>) -> Vec<String> {
        rendered(command.expect("the command should build"))
    }

    fn rejected(command: Result<Command, DatabaseError>) -> bool {
        matches!(command, Err(DatabaseError::InvalidArgument(_)))
    }

    #[test]
    fn set_options_are_ordered_condition_then_expiry() {
        let command = set(
            Data::from("k"),
            Data::from("v"),
            Some(Duration::from_millis(1500)),
            SetCondition::IfEqual(Data::from("old")),
        );
        assert_eq!(
            built(command),
            ["SET", "k", "v", "IFEQ", "old", "PX", "1500"]
        );
    }

    #[test]
    fn ttl_must_reach_a_whole_millisecond() {
        for ttl in [Duration::ZERO, Duration::from_micros(999)] {
            let command = set(
                Data::from("k"),
                Data::from("v"),
                Some(ttl),
                SetCondition::Always,
            );
            assert!(rejected(command));
        }
        let command = update_ttl(
            Data::from("k"),
            Duration::from_secs(2),
            ExpireCondition::Always,
        );
        assert_eq!(built(command), ["PEXPIRE", "k", "2000"]);
    }

    #[test]
    fn ttls_beyond_what_valkey_accepts_are_rejected() {
        for ttl in [Duration::MAX, MAX_TTL + Duration::from_millis(1)] {
            assert!(rejected(update_ttl(
                Data::from("k"),
                ttl,
                ExpireCondition::Always
            )));
        }
        assert!(update_ttl(Data::from("k"), MAX_TTL, ExpireCondition::Always).is_ok());
    }

    #[test]
    fn ttl_direction_is_the_last_argument() {
        let greater = update_ttl(
            Data::from("k"),
            Duration::from_secs(1),
            ExpireCondition::Greater,
        );
        let less = update_ttl(
            Data::from("k"),
            Duration::from_secs(1),
            ExpireCondition::Less,
        );
        assert_eq!(built(greater).last().map(String::as_str), Some("GT"));
        assert_eq!(built(less).last().map(String::as_str), Some("LT"));
    }

    #[test]
    fn concatenating_to_the_front_keeps_the_given_order() {
        // LPUSH pushes one value at a time, so the last argument ends up first.
        let command = list_concatenate(Data::from("l"), ["a", "b", "c"], ListEnd::Front);
        assert_eq!(built(command), ["LPUSH", "l", "c", "b", "a"]);
        let command = list_concatenate(Data::from("l"), ["a", "b", "c"], ListEnd::Back);
        assert_eq!(built(command), ["RPUSH", "l", "a", "b", "c"]);
    }

    #[test]
    fn exclusive_end_indexes_become_inclusive_stops() {
        assert_eq!(end_to_stop(None), Some(-1));
        assert_eq!(end_to_stop(Some(3)), Some(2));
        assert_eq!(end_to_stop(Some(-1)), Some(-2));
        assert_eq!(end_to_stop(Some(0)), None);
        assert_eq!(end_to_stop(Some(i64::MIN)), Some(i64::MIN));
    }

    #[test]
    fn empty_ranges_send_nothing_or_clear_the_list() {
        assert!(list_fetch(Data::from("l"), Some(2), Some(0)).is_none());
        assert!(
            sorted_set_fetch_by_rank(Data::from("z"), None, Some(0), SortedSetOrder::Ascending)
                .is_none()
        );
        // Valkey treats `LTRIM l 1 0` as an empty range.
        assert_eq!(
            rendered(list_retain(Data::from("l"), Some(2), Some(0))),
            ["LTRIM", "l", "1", "0"]
        );
        assert_eq!(
            rendered(list_retain(Data::from("l"), None, Some(10))),
            ["LTRIM", "l", "0", "9"]
        );
    }

    #[test]
    fn descending_rank_reads_are_reversed() {
        let command = sorted_set_fetch_by_rank(
            Data::from("z"),
            Some(0),
            Some(10),
            SortedSetOrder::Descending,
        )
        .expect("not an empty range");
        assert_eq!(
            rendered(command),
            ["ZRANGE", "z", "0", "9", "REV", "WITHSCORES"]
        );
    }

    #[test]
    fn descending_score_reads_swap_the_bounds() {
        let command = sorted_set_fetch_by_score(
            Data::from("z"),
            ScoreBound::Unbounded,
            ScoreBound::Exclusive(5.0),
            SortedSetOrder::Descending,
            None,
            Some(10),
        );
        assert_eq!(
            built(command),
            [
                "ZRANGE",
                "z",
                "(5",
                "-inf",
                "BYSCORE",
                "REV",
                "LIMIT",
                "0",
                "10",
                "WITHSCORES"
            ]
        );
    }

    #[test]
    fn ascending_score_reads_without_paging_have_no_limit() {
        let command = sorted_set_fetch_by_score(
            Data::from("z"),
            ScoreBound::Inclusive(1.5),
            ScoreBound::Unbounded,
            SortedSetOrder::Ascending,
            None,
            None,
        );
        assert_eq!(
            built(command),
            ["ZRANGE", "z", "1.5", "+inf", "BYSCORE", "WITHSCORES"]
        );
    }

    #[test]
    fn an_offset_without_a_count_reads_to_the_end() {
        let command = sorted_set_fetch_by_score(
            Data::from("z"),
            ScoreBound::Unbounded,
            ScoreBound::Unbounded,
            SortedSetOrder::Ascending,
            Some(20),
            None,
        );
        assert_eq!(
            built(command),
            [
                "ZRANGE",
                "z",
                "-inf",
                "+inf",
                "BYSCORE",
                "LIMIT",
                "20",
                "-1",
                "WITHSCORES"
            ]
        );
    }

    #[test]
    fn scores_use_valkey_spellings() {
        assert_eq!(format_score(f64::INFINITY).as_deref().ok(), Some("+inf"));
        assert_eq!(
            format_score(f64::NEG_INFINITY).as_deref().ok(),
            Some("-inf")
        );
        assert_eq!(format_score(1.5).as_deref().ok(), Some("1.5"));
        assert_eq!(format_score(-3.0).as_deref().ok(), Some("-3"));
        assert!(format_score(f64::NAN).is_err());
    }

    #[test]
    fn sorted_set_members_follow_their_scores() {
        let command = sorted_set_put_elements(Data::from("z"), [("a", 1.0), ("b", f64::INFINITY)]);
        assert_eq!(built(command), ["ZADD", "z", "1", "a", "+inf", "b"]);
        assert!(rejected(sorted_set_put_elements(
            Data::from("z"),
            [("a", f64::NAN)]
        )));
    }

    #[test]
    fn multi_element_commands_reject_empty_input() {
        assert!(rejected(set_add_elements(
            Data::from("s"),
            Vec::<&str>::new()
        )));
        assert!(rejected(get_batch(Vec::<&str>::new())));
        assert!(rejected(set_batch(Vec::<(&str, &str)>::new())));
        assert!(rejected(dictionary_set_fields(
            Data::from("d"),
            Vec::<(&str, &str)>::new()
        )));
        assert!(rejected(list_concatenate(
            Data::from("l"),
            Vec::<&str>::new(),
            ListEnd::Front
        )));
        assert!(rejected(sorted_set_put_elements(
            Data::from("z"),
            Vec::<(&str, f64)>::new()
        )));
    }
}
