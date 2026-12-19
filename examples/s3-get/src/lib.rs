//! Reads a JSON object from S3 by federating into an IAM role.
//!
//! Env:
//! - `ROLE_ARN`: the IAM role Momento federates into to read the bucket.
//! - `AWS_REGION`: the bucket's region, e.g. `us-west-2`.

use momento_functions_aws_s3::{CredentialsProvider, RetryPolicy, S3Client};
use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebError, WebResponse, WebResult, invoke};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct Request {
    bucket: String,
    key: String,
}

#[derive(Debug, Serialize)]
struct Response {
    message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    metadata: Vec<(String, String)>,
}

#[derive(Debug, Deserialize)]
struct MyStructure {
    a_number: u32,
    a_string: String,
}

invoke!(s3_get);
fn s3_get(Json(request): Json<Request>) -> WebResult<WebResponse> {
    let credentials =
        CredentialsProvider::new(&require_env("ROLE_ARN")?, &require_env("AWS_REGION")?)?;
    let client = S3Client::new(&credentials, RetryPolicy::Standard)?;

    log::info!(
        "getting object from s3, bucket {}, key {}",
        request.bucket,
        request.key
    );
    let (response, metadata): (MyStructure, Vec<(String, String)>) =
        match client.get(&request.bucket, &request.key) {
            Ok(Some(r)) => {
                let Json(value) = r.body;
                (value, r.metadata)
            }
            Ok(None) => {
                return Ok(WebResponse::new()
                    .with_status(404)
                    .with_body(Json(Response {
                        message: "Not found".to_string(),
                        metadata: Vec::new(),
                    }))?);
            }
            Err(e) => {
                return Ok(WebResponse::new()
                    .with_status(500)
                    .with_body(Json(Response {
                        message: format!("Failed to get object from S3: {e:?}"),
                        metadata: Vec::new(),
                    }))?);
            }
        };

    log::info!(
        "found response with a_number: {}, a_string: {}, metadata entries: {}",
        response.a_number,
        response.a_string,
        metadata.len()
    );
    Ok(WebResponse::new()
        .with_status(200)
        .with_body(Json(Response {
            message: format!("Found: {response:?}"),
            metadata,
        }))?)
}

fn require_env(name: &str) -> WebResult<String> {
    std::env::var(name).map_err(|_| WebError::message(format!("Missing {name} env var")))
}
