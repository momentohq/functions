//! Demonstrates the Momento database helpers: scalars with a TTL, a conditional write,
//! a dictionary and a leaderboard.
//!
//! Required env var: `DATABASE_NAME` - the Momento database to use.
//!
//! Invoke with `{"op": "scalar" | "dictionary" | "leaderboard"}`.

use std::time::Duration;

use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebError, WebResult, invoke};
use momento_functions_valkey::{Database, SetIfResult, SortedSetOrder};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Request {
    op: String,
}

invoke!(demo);
fn demo(Json(request): Json<Request>) -> WebResult<Json<Value>> {
    let database_name = std::env::var("DATABASE_NAME")
        .map_err(|_| WebError::message("DATABASE_NAME is not configured"))?;
    let database = Database::connect(database_name)?;

    match request.op.as_str() {
        "scalar" => scalar(&database),
        "dictionary" => dictionary(&database),
        "leaderboard" => leaderboard(&database),
        other => Err(WebError::message(format!("unknown op: {other}"))),
    }
}

fn scalar(database: &Database) -> WebResult<Json<Value>> {
    database.set("greeting", "hello", Some(Duration::from_secs(60)))?;
    // Reads may be served by a replica, so this can briefly miss the write above.
    let greeting: Option<String> = database.get("greeting")?;

    // Only the first of these writes. The replies to the writes are authoritative.
    let first = database.set_if_absent("claimed", "first", Some(Duration::from_secs(60)))?;
    let second = database.set_if_absent("claimed", "second", Some(Duration::from_secs(60)))?;

    Ok(Json(json!({
        "greeting": greeting,
        "first_claim_stored": first == SetIfResult::Stored,
        "second_claim_stored": second == SetIfResult::Stored,
    })))
}

fn dictionary(database: &Database) -> WebResult<Json<Value>> {
    database.dictionary_set_fields("user:1", [("name", "ada"), ("role", "admin")])?;
    let logins = database.dictionary_increment("user:1", "logins", 1)?;

    let fields = database
        .dictionary_fetch("user:1")?
        .unwrap_or_default()
        .into_iter()
        .map(|(field, value)| {
            (
                String::from_utf8_lossy(&field).into_owned(),
                String::from_utf8_lossy(&value).into_owned(),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();

    Ok(Json(json!({ "logins": logins, "fields": fields })))
}

fn leaderboard(database: &Database) -> WebResult<Json<Value>> {
    database
        .sorted_set_put_elements("scores", [("ada", 42.0), ("grace", 57.5), ("linus", 31.0)])?;

    let top_two: Vec<Value> = database
        .sorted_set_fetch_by_rank("scores", None, Some(2), SortedSetOrder::Descending)?
        .into_iter()
        .map(
            |(member, score)| json!({ "player": String::from_utf8_lossy(&member), "score": score }),
        )
        .collect();

    Ok(Json(json!({ "top_two": top_two })))
}
