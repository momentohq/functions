use std::time::Duration;

use crate::wit::momento::aws_secrets::aws_secrets::{self as aws_secrets};
use crate::{GetSecretValueRequest, SecretsError, SecretsManagerGetSecretValueError};
use momento_functions_aws_auth::{CredentialsProvider, RetryPolicy, RetryPolicyError};
use momento_functions_bytes::encoding::Extract;

/// Secrets Manager client for host interfaces.
///
/// This client uses Momento's host-provided AWS communication channel, which
/// is kept hot at all times. When your Function has not run in several days or more,
/// the channel is still hot and ready, keeping your Function invocations predictable
/// even when your demand is unpredictable.
pub struct SecretsManagerClient {
    client: aws_secrets::Client,
}

impl SecretsManagerClient {
    /// Create a new Secrets Manager client.
    ///
    /// Fails if a [`RetryPolicy::Custom`] is out of range.
    ///
    /// ```rust,no_run
    /// use momento_functions_aws_auth::{CredentialsProvider, RetryPolicy};
    /// use momento_functions_aws_secrets_manager::SecretsManagerClient;
    ///
    /// # fn client() -> Result<SecretsManagerClient, Box<dyn std::error::Error>> {
    /// let credentials = CredentialsProvider::new("arn:aws:iam::123456789012:role/my-role", "us-west-2")?;
    /// let client = SecretsManagerClient::new(&credentials, RetryPolicy::Standard)?;
    /// # Ok(client)
    /// # }
    /// ```
    pub fn new(
        credentials: &CredentialsProvider,
        retry: RetryPolicy,
    ) -> Result<Self, RetryPolicyError> {
        Ok(Self {
            client: aws_secrets::Client::new(credentials, retry).map_err(RetryPolicyError::from)?,
        })
    }

    /// Get a secret value from AWS Secrets Manager.
    ///
    /// If you would like to avoid repeated calls to AWS Secrets Manager to save on latency,
    /// pass a non-zero `allowed_staleness`. The secret is securely cached within the
    /// Function's context and is only accessible by the Function itself. Once the cached
    /// secret is older than `allowed_staleness`, the next call will go back to Secrets Manager.
    ///
    /// Pass `Duration::from_secs(0)` to always make the call to AWS.
    ///
    /// # Arguments
    /// * `request` - The request to send to Secrets Manager.
    /// * `allowed_staleness` - How long the cached secret may be reused before refetching.
    pub fn get_secret_value<T: Extract>(
        &self,
        request: GetSecretValueRequest,
        allowed_staleness: Duration,
    ) -> Result<T, SecretsManagerGetSecretValueError<T::Error>> {
        self.do_get_secret_value(request, allowed_staleness)
    }

    /// Like [`get_secret_value`](Self::get_secret_value), but always makes a request to
    /// Secrets Manager for the latest value.
    pub fn get_latest_secret_value<T: Extract>(
        &self,
        request: GetSecretValueRequest,
    ) -> Result<T, SecretsManagerGetSecretValueError<T::Error>> {
        self.do_get_secret_value(request, Duration::from_secs(0))
    }

    fn do_get_secret_value<T: Extract>(
        &self,
        request: GetSecretValueRequest,
        allowed_staleness: Duration,
    ) -> Result<T, SecretsManagerGetSecretValueError<T::Error>> {
        let response = self
            .client
            .get_secret_value(&aws_secrets::GetSecretValueRequest {
                secret_id: request.secret_id,
                version_id: request.version_id,
                version_stage: request.version_stage,
                allowed_staleness_seconds: allowed_staleness.as_secs(),
            })
            .map_err(SecretsError::from)?;

        // Normalize the secret to bytes regardless of which variant was returned.
        let secret_bytes = match response.secret {
            aws_secrets::SecretValue::SecretBytes(bytes) => bytes,
            aws_secrets::SecretValue::SecretString(s) => s.into_bytes(),
        };

        T::extract(secret_bytes.into())
            .map_err(|cause| SecretsManagerGetSecretValueError::ExtractFailed { cause })
    }
}
