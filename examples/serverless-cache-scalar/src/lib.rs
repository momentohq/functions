//! Demonstrates Serverless Cache scalar operations: get, set, set_if, and delete.
//!
//! Functions are not attached to a cache, so this one reads the cache to use from
//! the `CACHE_NAME` environment variable. Deploy it with that variable set, and an
//! execution role that can read and write the cache.

use std::time::Duration;

use momento_functions_bytes::Data;
use momento_functions_guest_web::{WebError, WebResult, invoke};
use momento_functions_serverless_cache::{self as cache, ConditionalSetResult, SetIfCondition};

invoke!(demo);
fn demo(_payload: Data) -> WebResult<String> {
    let cache_name = std::env::var("CACHE_NAME")
        .map_err(|_| WebError::message("Set CACHE_NAME to the cache this function should use"))?;
    let ttl = Duration::from_secs(60);
    let mut report = Vec::new();

    cache::set(&cache_name, "greeting", "Hello, World!", ttl)?;
    let greeting: Option<String> = cache::get(&cache_name, "greeting")?;
    report.push(format!("greeting: {greeting:?}"));

    cache::set(&cache_name, "counter", "0", ttl)?;

    cache::set(&cache_name, "temp-data", "temporary", ttl)?;
    cache::delete(&cache_name, "temp-data")?;
    let deleted: Option<String> = cache::get(&cache_name, "temp-data")?;
    report.push(format!("temp-data after delete: {deleted:?}"));

    // A fresh key, so the first conditional set stores and the second does not.
    cache::delete(&cache_name, "new-key")?;
    for value in ["first-value", "second-value"] {
        let result = cache::set_if(&cache_name, "new-key", value, ttl, SetIfCondition::Absent)?;
        report.push(format!(
            "set_if new-key={value} when absent: {}",
            stored(result)
        ));
    }

    let result = cache::set_if(
        &cache_name,
        "counter",
        "1",
        ttl,
        SetIfCondition::NotEqual("999".into()),
    )?;
    report.push(format!("set_if counter=1 when not 999: {}", stored(result)));
    let counter: Option<String> = cache::get(&cache_name, "counter")?;
    report.push(format!("counter: {counter:?}"));

    Ok(report.join("\n"))
}

fn stored(result: ConditionalSetResult<()>) -> &'static str {
    match result {
        ConditionalSetResult::Stored(()) => "stored",
        ConditionalSetResult::NotStored => "not stored",
    }
}
