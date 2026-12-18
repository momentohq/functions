/// Builder for a Secrets Manager `GetSecretValue` request.
///
/// Use `GetSecretValueRequest::new("your secret ID")` to construct what you need.
pub struct GetSecretValueRequest {
    pub(crate) secret_id: String,
    pub(crate) version_id: Option<String>,
    pub(crate) version_stage: Option<String>,
}

impl GetSecretValueRequest {
    /// Create a new request builder for the specified secret.
    ///
    /// # Arguments
    /// * `secret_id` - The name or ARN of the secret to retrieve.
    pub fn new(secret_id: impl Into<String>) -> Self {
        Self {
            secret_id: secret_id.into(),
            version_id: None,
            version_stage: None,
        }
    }

    /// Set the specific version of the secret to retrieve.
    pub fn version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }

    /// Set the version stage of the secret to retrieve (e.g., "AWSCURRENT", "AWSPENDING").
    pub fn version_stage(mut self, version_stage: impl Into<String>) -> Self {
        self.version_stage = Some(version_stage.into());
        self
    }
}
