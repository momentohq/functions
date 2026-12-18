use crate::wit::momento::serverless_cache::types;

/// The limit that refused a cache call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CacheLimit {
    /// Too many operations per second against this cache.
    #[error("too many requests per second")]
    RequestRate,
    /// Too many bytes per second against this cache.
    #[error("too many bytes per second")]
    Throughput,
    /// The item is larger than the cache allows. Carries the limit in bytes.
    #[error("the item exceeds the limit of {0} bytes")]
    ItemSize(u64),
}

impl From<types::Limit> for CacheLimit {
    fn from(limit: types::Limit) -> Self {
        match limit {
            types::Limit::RequestRate => CacheLimit::RequestRate,
            types::Limit::Throughput => CacheLimit::Throughput,
            types::Limit::ItemSize(limit) => CacheLimit::ItemSize(limit),
        }
    }
}
