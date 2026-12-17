use std::{collections::HashMap, time::Duration};

/// The fields and values of a dictionary, as raw bytes.
pub type DictionaryFields = HashMap<Vec<u8>, Vec<u8>>;

/// Whether a conditional `set` stored the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetIfResult {
    /// The value was stored.
    Stored,
    /// The condition was not met, so nothing was stored.
    NotStored,
}

/// The kind of value stored at a key, as reported by Valkey's `TYPE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemType {
    /// A string, written by the scalar methods.
    Scalar,
    /// A hash, written by the dictionary methods.
    Dictionary,
    /// A set.
    Set,
    /// A list.
    List,
    /// A sorted set.
    SortedSet,
    /// Another Valkey type, such as `stream`, by its Valkey name.
    Other(String),
}

/// The time to live of a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemTtl {
    /// The key does not exist.
    Missing,
    /// The key exists and never expires.
    NoExpiry,
    /// The key expires after this long.
    ExpiresIn(Duration),
}

/// The direction of a sorted set read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortedSetOrder {
    /// Lowest score or rank first.
    Ascending,
    /// Highest score or rank first.
    Descending,
}

/// One end of a score range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScoreBound {
    /// No limit: negative infinity as a minimum, positive infinity as a maximum.
    Unbounded,
    /// Scores equal to this are in range.
    Inclusive(f64),
    /// Scores equal to this are out of range.
    Exclusive(f64),
}
