use crate::wit::momento::aws_s3::aws_s3::{self as aws_s3};
use crate::{
    GetObjectResponse, PutObjectRequest, PutObjectResponse, S3Error, S3GetError, S3PutError,
};
use momento_functions_aws_auth::{CredentialsProvider, RetryPolicy, RetryPolicyError};
use momento_functions_bytes::{
    Data,
    encoding::{Encode, Extract},
};

/// S3 client for host interfaces.
///
/// This client uses Momento's host-provided AWS communication channel, which
/// is kept hot at all times. When your Function has not run in several days or more,
/// the channel is still hot and ready, keeping your Function invocations predictable
/// even when your demand is unpredictable.
pub struct S3Client {
    client: aws_s3::Client,
}

impl S3Client {
    /// Create a new S3 client.
    ///
    /// Fails if a [`RetryPolicy::Custom`] is out of range.
    ///
    /// ```rust,no_run
    /// use momento_functions_aws_auth::{CredentialsProvider, RetryPolicy};
    /// use momento_functions_aws_s3::S3Client;
    ///
    /// # fn client() -> Result<S3Client, Box<dyn std::error::Error>> {
    /// let credentials = CredentialsProvider::new("arn:aws:iam::123456789012:role/my-role", "us-west-2")?;
    /// let client = S3Client::new(&credentials, RetryPolicy::Standard)?;
    /// # Ok(client)
    /// # }
    /// ```
    pub fn new(
        credentials: &CredentialsProvider,
        retry: RetryPolicy,
    ) -> Result<Self, RetryPolicyError> {
        Ok(Self {
            client: aws_s3::Client::new(credentials, retry).map_err(RetryPolicyError::from)?,
        })
    }

    /// Put an object into an S3 bucket.
    ///
    /// Build the request with [`PutObjectRequest::new`] and, if needed,
    /// [`PutObjectRequest::with_metadata`]. You can use strings, bytes, or
    /// structs that implement [`Encode`] as the body. A [`Data`] body that is
    /// still on the host streams to S3 as it arrives.
    pub fn put<TBody: Encode>(
        &self,
        request: PutObjectRequest<TBody>,
    ) -> Result<PutObjectResponse, S3PutError<TBody::Error>> {
        let body: Data = request
            .body
            .try_serialize()
            .map_err(|e| S3PutError::EncodeFailed { cause: e })?;
        let output = self
            .client
            .put(aws_s3::PutObjectRequest {
                bucket: request.bucket,
                key: request.key,
                body: body.into(),
                metadata: request.metadata,
            })
            .map_err(S3Error::from)?;
        Ok(PutObjectResponse {
            etag: output.etag,
            version_id: output.version_id,
            expiration: output.expiration,
        })
    }

    /// Get an object from an S3 bucket along with its user-defined metadata.
    ///
    /// Returns `Ok(None)` if the object was not found. Extract the body as
    /// [`Data`] to pass it along without reading it into your function's memory.
    pub fn get<TBody: Extract>(
        &self,
        bucket: impl Into<String>,
        key: impl Into<String>,
    ) -> Result<Option<GetObjectResponse<TBody>>, S3GetError<TBody::Error>> {
        let Some(output) = self
            .client
            .get(&aws_s3::GetObjectRequest {
                bucket: bucket.into(),
                key: key.into(),
            })
            .map_err(S3Error::from)?
        else {
            return Ok(None);
        };
        let body = TBody::extract(Data::from(output.body))
            .map_err(|e| S3GetError::ExtractFailed { cause: e })?;
        Ok(Some(GetObjectResponse {
            body,
            metadata: output.metadata,
        }))
    }
}
