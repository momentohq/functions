/// The cache that holds cached responses. Functions aren't attached to a cache, so the
/// function is deployed with `CACHE_NAME` set in its environment.
pub(crate) fn cache_name() -> String {
    std::env::var("CACHE_NAME").unwrap_or_else(|_| "default-cache".to_string())
}
