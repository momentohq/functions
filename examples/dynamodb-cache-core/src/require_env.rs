use momento_functions_guest_web::{WebError, WebResult};

/// A missing env var is this Function's misconfiguration, not the caller's
/// mistake, so it stays a 500.
pub fn require_env(name: &str) -> WebResult<String> {
    std::env::var(name).map_err(|_| {
        log::error!("Missing {name} env var");
        WebError::message(format!("Missing {name} env var"))
    })
}
