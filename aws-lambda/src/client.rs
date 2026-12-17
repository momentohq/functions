use momento_functions_aws_auth::{CredentialsProvider, RetryPolicy, RetryPolicyError};
use momento_functions_bytes::Data;

use crate::{InvokeRequest, wit::momento::aws_lambda::aws_lambda as wit};

/// Lambda client for host interfaces.
///
/// This client uses Momento's host-provided AWS communication channel, which
/// is kept hot at all times. When your Function has not run in several days or more,
/// the channel is still hot and ready, keeping your Function invocations predictable
/// even when your demand is unpredictable.
pub struct LambdaClient {
    client: wit::Client,
}

/// An error returned by the host Lambda interface.
#[derive(Debug, thiserror::Error)]
pub enum LambdaError {
    /// The request was not authorized. Not retryable without changing credentials or permissions.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The request was malformed. Not retryable without changing the request.
    #[error("malformed request: {0}")]
    Malformed(String),
    /// The request failed for some other reason.
    #[error("Lambda request failed: {0}")]
    Other(String),
    /// Lambda is throttling requests. Transient; back off and retry.
    #[error("Lambda throttled the request: {0}")]
    Throttled(String),
}

impl From<wit::LambdaError> for LambdaError {
    fn from(error: wit::LambdaError) -> Self {
        match error {
            wit::LambdaError::Unauthorized(message) => Self::Unauthorized(message),
            wit::LambdaError::Malformed(message) => Self::Malformed(message),
            wit::LambdaError::Other(message) => Self::Other(message),
            wit::LambdaError::Throttled(message) => Self::Throttled(message),
        }
    }
}

/// The result of a Lambda invocation.
pub struct InvokeResponse {
    /// The HTTP status code of the invocation.
    pub status_code: i32,
    /// The function's response, if it returned one. Read on demand to avoid unnecessary allocation.
    pub payload: Option<Data>,
    /// The base64-encoded last 4 KB of the execution log, when a log tail was requested.
    pub log_result: Option<String>,
    /// The version of the function that ran.
    pub executed_version: Option<String>,
}

impl LambdaClient {
    /// Create a new Lambda client with the standard retry policy.
    ///
    /// ```rust,no_run
    /// use momento_functions_aws_lambda::{InvokeRequest, LambdaClient, provider};
    ///
    /// let credentials = match provider("arn:aws:iam::123456789012:role/my-role", "us-east-1") {
    ///     Ok(credentials) => credentials,
    ///     Err(e) => {
    ///         eprintln!("failed to build credentials: {e}");
    ///         return;
    ///     }
    /// };
    /// let client = match LambdaClient::new(&credentials) {
    ///     Ok(client) => client,
    ///     Err(e) => {
    ///         eprintln!("failed to build client: {e:?}");
    ///         return;
    ///     }
    /// };
    /// match client.invoke(InvokeRequest::new("my_lambda_function").with_payload("hello world")) {
    ///     Ok(response) => println!("status: {}", response.status_code),
    ///     Err(e) => eprintln!("invoke failed: {e}"),
    /// }
    /// ```
    pub fn new(credentials: &CredentialsProvider) -> Result<Self, RetryPolicyError> {
        Self::with_retry_policy(credentials, RetryPolicy::Standard)
    }

    /// Create a new Lambda client that retries failed calls according to `retry`.
    pub fn with_retry_policy(
        credentials: &CredentialsProvider,
        retry: RetryPolicy,
    ) -> Result<Self, RetryPolicyError> {
        Ok(Self {
            client: wit::Client::new(credentials, retry)?,
        })
    }

    /// Invoke a Lambda function.
    pub fn invoke(&self, request: InvokeRequest) -> Result<InvokeResponse, LambdaError> {
        let output = self.client.invoke(request.into())?;
        Ok(InvokeResponse {
            status_code: output.status_code,
            payload: output.payload.map(Data::from),
            log_result: output.log_result,
            executed_version: output.executed_version,
        })
    }
}
