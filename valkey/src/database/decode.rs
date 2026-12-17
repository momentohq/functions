//! Decoders for the replies to the commands behind [`Database`](super::Database).

use std::collections::HashMap;

use momento_functions_bytes::Data;

use super::{DatabaseError, ItemTtl, ItemType, SetIfResult};
use crate::Value;

type Decoded<T> = Result<T, DatabaseError>;

fn unexpected(command: &'static str, expected: &'static str, actual: &Value) -> DatabaseError {
    DatabaseError::UnexpectedResponse {
        command,
        expected,
        actual: actual.kind(),
    }
}

/// Valkey's own error replies, such as `WRONGTYPE`, arrive as values rather than as errors.
pub(crate) fn reject_error(value: Value) -> Decoded<Value> {
    match value {
        Value::SimpleError(message) => Err(DatabaseError::Server(message)),
        value => Ok(value),
    }
}

pub(crate) fn bytes(data: Data) -> Decoded<Vec<u8>> {
    data.try_into_bytes()
        .map_err(|e| DatabaseError::Extract(Box::new(e)))
}

pub(crate) fn ok(command: &'static str, value: Value) -> Decoded<()> {
    match value {
        Value::Ok => Ok(()),
        Value::SimpleString(s) if s == "OK" => Ok(()),
        other => Err(unexpected(command, "ok", &other)),
    }
}

pub(crate) fn stored(command: &'static str, value: Value) -> Decoded<SetIfResult> {
    match value {
        Value::Ok => Ok(SetIfResult::Stored),
        Value::SimpleString(s) if s == "OK" => Ok(SetIfResult::Stored),
        Value::Nil => Ok(SetIfResult::NotStored),
        other => Err(unexpected(command, "ok or nil", &other)),
    }
}

pub(crate) fn optional_data(command: &'static str, value: Value) -> Decoded<Option<Data>> {
    match value {
        Value::Nil => Ok(None),
        Value::Data(data) => Ok(Some(data)),
        other => Err(unexpected(command, "data or nil", &other)),
    }
}

fn parse<T: std::str::FromStr>(
    command: &'static str,
    expected: &'static str,
    text: &[u8],
    original: &'static str,
) -> Decoded<T> {
    std::str::from_utf8(text)
        .ok()
        .and_then(|text| text.parse().ok())
        .ok_or(DatabaseError::UnexpectedResponse {
            command,
            expected,
            actual: original,
        })
}

/// Valkey sometimes sends integers as strings.
pub(crate) fn integer(command: &'static str, value: Value) -> Decoded<i64> {
    match value {
        Value::Int(i) => Ok(i),
        Value::SimpleString(s) => parse(command, "integer", s.as_bytes(), "simple-string"),
        Value::Data(data) => parse(command, "integer", &bytes(data)?, "data"),
        other => Err(unexpected(command, "integer", &other)),
    }
}

pub(crate) fn count(command: &'static str, value: Value) -> Decoded<u64> {
    let integer = integer(command, value)?;
    u64::try_from(integer).map_err(|_| DatabaseError::UnexpectedResponse {
        command,
        expected: "non-negative integer",
        actual: "negative int",
    })
}

pub(crate) fn optional_count(command: &'static str, value: Value) -> Decoded<Option<u64>> {
    match value {
        Value::Nil => Ok(None),
        value => count(command, value).map(Some),
    }
}

pub(crate) fn flag(command: &'static str, value: Value) -> Decoded<bool> {
    match integer(command, value)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(DatabaseError::UnexpectedResponse {
            command,
            expected: "0 or 1",
            actual: "int",
        }),
    }
}

/// Accepts the `inf`, `+inf` and `-inf` spellings Valkey uses for infinite scores.
pub(crate) fn score(command: &'static str, value: Value) -> Decoded<f64> {
    match value {
        Value::Int(i) => Ok(i as f64),
        Value::SimpleString(s) => parse(command, "score", s.as_bytes(), "simple-string"),
        Value::Data(data) => parse(command, "score", &bytes(data)?, "data"),
        other => Err(unexpected(command, "score", &other)),
    }
}

pub(crate) fn optional_score(command: &'static str, value: Value) -> Decoded<Option<f64>> {
    match value {
        Value::Nil => Ok(None),
        value => score(command, value).map(Some),
    }
}

/// A nil reply stands for an empty collection.
pub(crate) fn bulk(command: &'static str, value: Value) -> Decoded<Vec<Value>> {
    match value {
        Value::Bulk(bulk) => Ok(bulk.collect()),
        Value::Nil => Ok(Vec::new()),
        other => Err(unexpected(command, "bulk", &other)),
    }
}

pub(crate) fn data_list(command: &'static str, value: Value) -> Decoded<Vec<Vec<u8>>> {
    bulk(command, value)?
        .into_iter()
        .map(|element| match element {
            Value::Data(data) => bytes(data),
            other => Err(unexpected(command, "data element", &other)),
        })
        .collect()
}

pub(crate) fn optional_data_list(
    command: &'static str,
    value: Value,
) -> Decoded<Vec<Option<Data>>> {
    bulk(command, value)?
        .into_iter()
        .map(|element| optional_data(command, element))
        .collect()
}

pub(crate) fn optional_score_list(
    command: &'static str,
    value: Value,
) -> Decoded<Vec<Option<f64>>> {
    bulk(command, value)?
        .into_iter()
        .map(|element| optional_score(command, element))
        .collect()
}

pub(crate) fn flag_list(command: &'static str, value: Value) -> Decoded<Vec<bool>> {
    bulk(command, value)?
        .into_iter()
        .map(|element| flag(command, element))
        .collect()
}

/// A flat `[key, value, key, value, ...]` reply.
pub(crate) fn field_map(command: &'static str, value: Value) -> Decoded<HashMap<Vec<u8>, Vec<u8>>> {
    let mut elements = bulk(command, value)?.into_iter();
    let mut map = HashMap::new();
    while let Some(field) = elements.next() {
        let Some(value) = elements.next() else {
            return Err(DatabaseError::UnexpectedResponse {
                command,
                expected: "an even number of elements",
                actual: "bulk",
            });
        };
        match (field, value) {
            (Value::Data(field), Value::Data(value)) => {
                map.insert(bytes(field)?, bytes(value)?);
            }
            (Value::Data(_), other) | (other, _) => {
                return Err(unexpected(command, "data element", &other));
            }
        }
    }
    Ok(map)
}

/// Members with their scores, as sent with `WITHSCORES`. RESP2 replies are flat
/// (`[member, score, member, score, ...]`); RESP3 replies, which managed clusters may send, are
/// nested (`[[member, score], ...]`).
pub(crate) fn scored_members(command: &'static str, value: Value) -> Decoded<Vec<(Vec<u8>, f64)>> {
    let mut elements = bulk(command, value)?.into_iter().peekable();
    let nested = matches!(elements.peek(), Some(Value::Bulk(_)));
    let mut members = Vec::new();
    if nested {
        for pair in elements {
            let Value::Bulk(pair) = pair else {
                return Err(unexpected(command, "member and score pair", &pair));
            };
            let mut pair = pair.collect::<Vec<_>>().into_iter();
            match (pair.next(), pair.next(), pair.next()) {
                (Some(Value::Data(member)), Some(member_score), None) => {
                    members.push((bytes(member)?, score(command, member_score)?));
                }
                _ => {
                    return Err(DatabaseError::UnexpectedResponse {
                        command,
                        expected: "member and score pair",
                        actual: "bulk",
                    });
                }
            }
        }
        return Ok(members);
    }
    while let Some(member) = elements.next() {
        let Some(member_score) = elements.next() else {
            return Err(DatabaseError::UnexpectedResponse {
                command,
                expected: "an even number of elements",
                actual: "bulk",
            });
        };
        match member {
            Value::Data(member) => members.push((bytes(member)?, score(command, member_score)?)),
            other => return Err(unexpected(command, "data element", &other)),
        }
    }
    Ok(members)
}

/// `TYPE` replies `none` for a missing key.
pub(crate) fn item_type(command: &'static str, value: Value) -> Decoded<Option<ItemType>> {
    let name = match value {
        Value::SimpleString(name) => name,
        Value::Data(data) => String::from_utf8_lossy(&bytes(data)?).into_owned(),
        other => return Err(unexpected(command, "type name", &other)),
    };
    Ok(match name.as_str() {
        "none" => None,
        "string" => Some(ItemType::Scalar),
        "hash" => Some(ItemType::Dictionary),
        "set" => Some(ItemType::Set),
        "list" => Some(ItemType::List),
        "zset" => Some(ItemType::SortedSet),
        _ => Some(ItemType::Other(name)),
    })
}

pub(crate) fn item_ttl(command: &'static str, value: Value) -> Decoded<ItemTtl> {
    ItemTtl::from_millis(integer(command, value)?).ok_or(DatabaseError::UnexpectedResponse {
        command,
        expected: "-2, -1 or a number of milliseconds",
        actual: "negative int",
    })
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::Bulk;

    fn data(text: &str) -> Value {
        Value::Data(Data::from(text))
    }

    fn bulk_of(values: Vec<Value>) -> Value {
        Value::Bulk(Bulk::from(values))
    }

    #[test]
    fn field_map_pairs_up_a_flat_reply() {
        let reply = bulk_of(vec![data("a"), data("1"), data("b"), data("2")]);
        let map = field_map("HGETALL", reply).expect("a well-formed reply decodes");
        assert_eq!(map.get(b"a".as_slice()), Some(&b"1".to_vec()));
        assert_eq!(map.get(b"b".as_slice()), Some(&b"2".to_vec()));
    }

    #[test]
    fn field_map_rejects_an_odd_reply() {
        let reply = bulk_of(vec![data("a"), data("1"), data("b")]);
        assert!(matches!(
            field_map("HGETALL", reply),
            Err(DatabaseError::UnexpectedResponse {
                command: "HGETALL",
                ..
            })
        ));
    }

    #[test]
    fn nil_is_an_empty_collection() {
        assert!(
            field_map("HGETALL", Value::Nil)
                .expect("nil decodes")
                .is_empty()
        );
        assert!(
            data_list("SMEMBERS", Value::Nil)
                .expect("nil decodes")
                .is_empty()
        );
    }

    #[test]
    fn scored_members_parse_infinite_and_integer_scores() {
        let reply = bulk_of(vec![
            data("low"),
            data("-inf"),
            data("mid"),
            data("1.5"),
            data("high"),
            data("inf"),
        ]);
        let members = scored_members("ZRANGE", reply).expect("a well-formed reply decodes");
        assert_eq!(members.len(), 3);
        assert_eq!(members[0], (b"low".to_vec(), f64::NEG_INFINITY));
        assert_eq!(members[1], (b"mid".to_vec(), 1.5));
        assert_eq!(members[2], (b"high".to_vec(), f64::INFINITY));
    }

    #[test]
    fn scored_members_accept_nested_pairs() {
        let pair = |member: &str, score: &str| bulk_of(vec![data(member), data(score)]);
        let reply = bulk_of(vec![pair("a", "1"), pair("b", "-inf")]);
        let members = scored_members("ZRANGE", reply).expect("nested pairs decode");
        assert_eq!(
            members,
            vec![(b"a".to_vec(), 1.0), (b"b".to_vec(), f64::NEG_INFINITY)]
        );
        let lopsided = bulk_of(vec![bulk_of(vec![data("a")])]);
        assert!(scored_members("ZRANGE", lopsided).is_err());
    }

    #[test]
    fn scored_members_reject_an_unscored_member() {
        let reply = bulk_of(vec![data("lonely")]);
        assert!(scored_members("ZRANGE", reply).is_err());
    }

    #[test]
    fn integers_may_arrive_as_strings() {
        assert!(matches!(integer("INCRBY", data("42")), Ok(42)));
        assert!(matches!(integer("INCRBY", Value::Int(-3)), Ok(-3)));
        assert!(integer("INCRBY", data("forty-two")).is_err());
        assert!(count("LLEN", Value::Int(-1)).is_err());
    }
}
