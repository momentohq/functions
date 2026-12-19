//! Turns Valkey's replies into the types that [`Client`](crate::Client)'s typed methods return.

use std::error::Error;

use momento_functions_bytes::encoding::Extract;

use crate::{CommandError, Expiration, Value};

type Parsed<T, E> = Result<T, CommandError<E>>;

/// The error for a reply no parser here accepts. Every parser ends up here for an error
/// reply, which is what makes those an `Err`.
fn unexpected<E: Error + 'static>(value: Value, expected: &'static str) -> CommandError<E> {
    match value {
        Value::SimpleError(message) => CommandError::Reply(message),
        _ => CommandError::UnexpectedReply { expected },
    }
}

pub(crate) fn integer<E: Error + 'static>(value: Value) -> Parsed<i64, E> {
    match value {
        Value::Int(integer) => Ok(integer),
        other => Err(unexpected(other, "an integer")),
    }
}

/// How many of something there are.
pub(crate) fn count<E: Error + 'static>(value: Value) -> Parsed<u64, E> {
    u64::try_from(integer(value)?).map_err(|_| CommandError::UnexpectedReply {
        expected: "a count",
    })
}

/// Whether the command did, or found, the one thing it was asked about.
pub(crate) fn flag<E: Error + 'static>(value: Value) -> Parsed<bool, E> {
    Ok(integer(value)? == 1)
}

/// A position or length, where nil or a negative number means there is none.
pub(crate) fn optional_count<E: Error + 'static>(value: Value) -> Parsed<Option<u64>, E> {
    match value {
        Value::Nil => Ok(None),
        value => Ok(u64::try_from(integer(value)?).ok()),
    }
}

pub(crate) fn ok<E: Error + 'static>(value: Value) -> Parsed<(), E> {
    match value {
        Value::Ok => Ok(()),
        other => Err(unexpected(other, "OK")),
    }
}

/// OK if a conditional write happened, nil if its condition was not met.
pub(crate) fn written<E: Error + 'static>(value: Value) -> Parsed<bool, E> {
    match value {
        Value::Nil => Ok(false),
        value => ok(value).map(|()| true),
    }
}

pub(crate) fn required<T: Extract>(value: Value) -> Parsed<T, T::Error> {
    match value {
        Value::Data(data) => T::extract(data).map_err(CommandError::Value),
        other => Err(unexpected(other, "data")),
    }
}

pub(crate) fn optional<T: Extract>(value: Value) -> Parsed<Option<T>, T::Error> {
    match value {
        Value::Nil => Ok(None),
        value => required(value).map(Some),
    }
}

/// A hash field's name.
pub(crate) fn text<E: Error + 'static>(value: Value) -> Parsed<String, E> {
    const EXPECTED: &str = "UTF-8 text";
    match value {
        Value::Data(data) => {
            String::extract(data).map_err(|_| CommandError::UnexpectedReply { expected: EXPECTED })
        }
        other => Err(unexpected(other, EXPECTED)),
    }
}

pub(crate) fn float<E: Error + 'static>(value: Value) -> Parsed<f64, E> {
    text(value)?
        .parse()
        .map_err(|_| CommandError::UnexpectedReply {
            expected: "a number",
        })
}

pub(crate) fn optional_float<E: Error + 'static>(value: Value) -> Parsed<Option<f64>, E> {
    match value {
        Value::Nil => Ok(None),
        value => float(value).map(Some),
    }
}

/// `convert` turns Valkey's milliseconds into the caller's notion of time.
pub(crate) fn expiration<T, E: Error + 'static>(
    value: Value,
    convert: impl FnOnce(u64) -> T,
) -> Parsed<Expiration<T>, E> {
    match integer(value)? {
        -2 => Ok(Expiration::Missing),
        -1 => Ok(Expiration::Never),
        milliseconds => match u64::try_from(milliseconds) {
            Ok(milliseconds) => Ok(Expiration::Expires(convert(milliseconds))),
            Err(_) => Err(CommandError::UnexpectedReply {
                expected: "an expiration",
            }),
        },
    }
}

/// The elements of an array reply. Some commands answer nil when the key is missing and
/// some an empty array, so both are empty here.
pub(crate) fn elements<E: Error + 'static>(value: Value) -> Parsed<impl Iterator<Item = Value>, E> {
    let elements = match value {
        Value::Bulk(bulk) => Some(bulk),
        Value::Nil => None,
        other => return Err(unexpected(other, "an array")),
    };
    Ok(elements.into_iter().flatten())
}

/// Every element of an array reply, each parsed by `parse`.
pub(crate) fn list<T, E: Error + 'static>(
    value: Value,
    parse: impl FnMut(Value) -> Parsed<T, E>,
) -> Parsed<Vec<T>, E> {
    elements(value)?.map(parse).collect()
}

/// Sorted set members and their scores. A database answers `member score member score`,
/// but a managed cluster puts each member and its score in an array of their own.
pub(crate) fn scored<T: Extract>(value: Value) -> Parsed<Vec<(T, f64)>, T::Error> {
    let flat = elements(value)?.flat_map(|element| -> Box<dyn Iterator<Item = Value>> {
        match element {
            Value::Bulk(pair) => Box::new(pair),
            element => Box::new(std::iter::once(element)),
        }
    });
    pairs(flat, required, float)
}

/// Pairs up the elements of a flat array reply, as in `member score member score`.
pub(crate) fn pairs<A, B, E: Error + 'static, C: FromIterator<(A, B)>>(
    mut elements: impl Iterator<Item = Value>,
    first: impl Fn(Value) -> Parsed<A, E>,
    second: impl Fn(Value) -> Parsed<B, E>,
) -> Parsed<C, E> {
    std::iter::from_fn(|| {
        let a = elements.next()?;
        let Some(b) = elements.next() else {
            return Some(Err(CommandError::UnexpectedReply {
                expected: "an even number of elements",
            }));
        };
        Some(first(a).and_then(|a| Ok((a, second(b)?))))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use std::{assert_matches, convert::Infallible};

    use momento_functions_bytes::encoding::Json;

    use super::*;

    fn data(text: &str) -> Value {
        Value::Data(text.into())
    }

    fn wrong_type() -> Value {
        Value::SimpleError("WRONGTYPE".to_string())
    }

    #[test]
    fn an_error_reply_is_an_error_whatever_was_expected() {
        fn assert_reply<T, E: Error + 'static>(parsed: Parsed<T, E>) {
            assert!(matches!(parsed, Err(CommandError::Reply(m)) if m == "WRONGTYPE"));
        }
        assert_reply(integer::<Infallible>(wrong_type()));
        assert_reply(count::<Infallible>(wrong_type()));
        assert_reply(flag::<Infallible>(wrong_type()));
        assert_reply(optional_count::<Infallible>(wrong_type()));
        assert_reply(ok::<Infallible>(wrong_type()));
        assert_reply(written::<Infallible>(wrong_type()));
        assert_reply(required::<String>(wrong_type()));
        assert_reply(optional::<String>(wrong_type()));
        assert_reply(text::<Infallible>(wrong_type()));
        assert_reply(float::<Infallible>(wrong_type()));
        assert_reply(optional_float::<Infallible>(wrong_type()));
        assert_reply(expiration::<_, Infallible>(wrong_type(), |ms| ms));
        assert_reply(list::<_, Infallible>(wrong_type(), count));
    }

    #[test]
    fn a_missing_value_is_none_and_a_bad_one_is_an_error() {
        assert_matches!(optional::<String>(Value::Nil), Ok(None));
        assert_matches!(optional::<String>(data("v")), Ok(Some(v)) if v == "v");
        assert!(matches!(
            optional::<Json<u32>>(data("not json")),
            Err(CommandError::Value(_))
        ));
        assert_matches!(
            required::<String>(Value::Nil),
            Err(CommandError::UnexpectedReply { .. })
        );
    }

    #[test]
    fn negative_numbers_mean_different_things() {
        assert_matches!(
            count::<Infallible>(Value::Int(-1)),
            Err(CommandError::UnexpectedReply { .. })
        );
        assert_matches!(optional_count::<Infallible>(Value::Int(-1)), Ok(None));
        let parse = |n| expiration::<_, Infallible>(Value::Int(n), |ms| ms);
        assert_matches!(parse(-2), Ok(Expiration::Missing));
        assert_matches!(parse(-1), Ok(Expiration::Never));
        assert_matches!(parse(5), Ok(Expiration::Expires(5)));
        assert_matches!(parse(-3), Err(CommandError::UnexpectedReply { .. }));
    }

    #[test]
    fn floats_parse_the_way_valkey_prints_them() {
        for (printed, expected) in [
            ("2.5", 2.5),
            ("1e+17", 1e17),
            ("inf", f64::INFINITY),
            ("-inf", f64::NEG_INFINITY),
        ] {
            assert_matches!(float::<Infallible>(data(printed)), Ok(f) if f == expected);
        }
    }

    #[test]
    fn pairs_come_from_neighbouring_elements() {
        let parse = |elements: Vec<Value>| {
            pairs::<_, _, _, Vec<_>>(elements.into_iter(), required::<String>, float)
        };
        assert_eq!(
            parse(vec![data("a"), data("1"), data("b"), data("2.5")]).expect("pairs parse"),
            [("a".to_string(), 1.0), ("b".to_string(), 2.5)]
        );
        assert_matches!(
            parse(vec![data("a")]),
            Err(CommandError::UnexpectedReply { .. })
        );
    }
}
