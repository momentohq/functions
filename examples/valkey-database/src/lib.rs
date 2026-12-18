//! Keeps a leaderboard in a Momento Valkey database. Each request submits a player's score
//! and answers with the top ten. Pass the database name via `DATABASE_NAME` when deploying.
//!
//! Reads can be answered by a replica, so the top ten may not have the new score yet.

use std::time::Duration;

use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebResult, invoke};
use momento_functions_valkey::{SetOptions, ZAddOptions, ZRange, get_database_client};

const LEADERBOARD: &str = "leaderboard";
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(serde::Deserialize, serde::Serialize)]
struct Submission {
    player: String,
    score: f64,
}

#[derive(serde::Serialize)]
struct Standings {
    submissions: i64,
    top: Vec<Submission>,
}

invoke!(submit_score);
fn submit_score(Json(submission): Json<Submission>) -> WebResult<Json<Standings>> {
    let client = get_database_client(std::env::var("DATABASE_NAME")?)?;

    let player = submission.player.as_str();
    client.zadd(
        LEADERBOARD,
        [(player, submission.score)],
        ZAddOptions::new().if_greater(),
    )?;
    let submissions = client.incr("submissions")?;
    client.set(
        format!("latest:{player}"),
        Json(&submission),
        SetOptions::new().ttl(A_DAY),
    )?;

    let top = client
        .zrange_with_scores(LEADERBOARD, ZRange::by_rank(0, 9).rev())?
        .into_iter()
        .map(|(player, score)| Submission { player, score })
        .collect();
    Ok(Json(Standings { submissions, top }))
}
