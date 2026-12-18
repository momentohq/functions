//! Demonstrates fetching a secret from AWS Secrets Manager via Momento's
//! host-managed AWS channel. Returns only the length of the secret to avoid
//! leaking the value.
//!
//! Imagine the secret has been stored as:
//! ```json
//! { "token": "my super secret JWT for my service" }
//! ```
//!
//! Env:
//! - `ROLE_ARN`: the IAM role Momento federates into to read the secret.
//! - `AWS_REGION`: the secret's region, e.g. `us-west-2`.

use std::time::Duration;

use momento_functions_aws_secrets_manager::{
    CredentialsProvider, GetSecretValueRequest, RetryPolicy, SecretsManagerClient,
};
use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::{WebError, WebResponse, WebResult, invoke};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct Request {
    secret_name: String,
}

#[derive(Debug, Serialize)]
struct Response {
    message: String,
}

#[derive(Debug, Deserialize)]
struct MySecret {
    pub token: String,
}

invoke!(secrets_manager_get);
fn secrets_manager_get(Json(request): Json<Request>) -> WebResult<WebResponse> {
    let credentials =
        CredentialsProvider::new(&require_env("ROLE_ARN")?, &require_env("AWS_REGION")?)?;
    let client = SecretsManagerClient::new(&credentials, RetryPolicy::Standard)?;

    // How long the in-context secret cache may be reused before refetching.
    let allowed_staleness = Duration::from_secs(5 * 60);

    log::info!("Retrieving secret: {}", request.secret_name);

    let Json(secret): Json<MySecret> = match client.get_secret_value(
        GetSecretValueRequest::new(&request.secret_name),
        allowed_staleness,
    ) {
        Ok(s) => s,
        Err(e) => {
            log::error!("Failed to retrieve secret: {e:?}");
            return Ok(WebResponse::new()
                .with_status(500)
                .with_body(Json(Response {
                    message: format!("Failed to retrieve secret: {e:?}"),
                }))?);
        }
    };

    if secret.token.is_empty() {
        log::error!("The token should have had a value, but we got an empty string instead");
        return Ok(WebResponse::new()
            .with_status(500)
            .with_body(Json(Response {
                message: "Failed to retrieve secret: the value returned was not valid".to_string(),
            }))?);
    }

    log::info!("Successfully retrieved secret");
    Ok(WebResponse::new()
        .with_status(200)
        .with_body(Json(Response {
            message: format!(
                "Secret retrieved successfully! Secret length: {}",
                secret.token.len()
            ),
        }))?)
}

fn require_env(name: &str) -> WebResult<String> {
    std::env::var(name).map_err(|_| WebError::message(format!("Missing {name} env var")))
}
