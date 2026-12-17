use momento_functions_bytes::Data;

use crate::wit::momento::aws_lambda::aws_lambda as wit;

/// A request to invoke a Lambda function.
///
/// By default this is a synchronous request-response invocation without a log tail.
///
/// ```rust,no_run
/// use momento_functions_aws_lambda::InvokeRequest;
///
/// let request = InvokeRequest::new("my_lambda_function")
///     .with_qualifier("v1")
///     .with_payload(r#"{"hello": "world"}"#);
/// ```
pub struct InvokeRequest {
    function_name: String,
    qualifier: Option<String>,
    payload: Option<Data>,
    invocation_type: wit::InvocationType,
}

impl InvokeRequest {
    /// Invoke the function with this name or ARN.
    pub fn new(function_name: impl Into<String>) -> Self {
        Self {
            function_name: function_name.into(),
            qualifier: None,
            payload: None,
            invocation_type: wit::InvocationType::RequestResponse(
                wit::InvokeSynchronousParameters {
                    log_type: None,
                    client_context: None,
                },
            ),
        }
    }

    /// Invoke a specific version or alias.
    pub fn with_qualifier(mut self, qualifier: impl Into<String>) -> Self {
        self.qualifier = Some(qualifier.into());
        self
    }

    /// Send a payload. A [`Data`] still on the host streams through.
    pub fn with_payload(mut self, payload: impl Into<Data>) -> Self {
        self.payload = Some(payload.into());
        self
    }

    /// Invoke asynchronously: Lambda queues the event and the response has no payload.
    pub fn event(mut self) -> Self {
        self.invocation_type = wit::InvocationType::Event;
        self
    }

    /// Validate the parameters and permissions without running the function.
    pub fn dry_run(mut self) -> Self {
        self.invocation_type = wit::InvocationType::DryRun;
        self
    }

    /// Return the last 4 KB of the function's execution log in the response.
    /// Only meaningful for synchronous invocations.
    pub fn with_log_tail(mut self) -> Self {
        if let wit::InvocationType::RequestResponse(parameters) = &mut self.invocation_type {
            parameters.log_type = Some(wit::LogType::Tail);
        }
        self
    }

    /// Pass client context to the function. Only meaningful for synchronous invocations.
    pub fn with_client_context(mut self, client_context: impl Into<String>) -> Self {
        if let wit::InvocationType::RequestResponse(parameters) = &mut self.invocation_type {
            parameters.client_context = Some(client_context.into());
        }
        self
    }
}

impl From<InvokeRequest> for wit::InvokeRequest {
    fn from(request: InvokeRequest) -> Self {
        Self {
            function_name: request.function_name,
            qualifier: request.qualifier,
            payload: request.payload.map(Into::into),
            invocation_type: request.invocation_type,
        }
    }
}
