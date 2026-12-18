/// The response from a successful S3 put.
pub struct PutObjectResponse {
    /// Entity tag assigned by S3 to the stored object.
    pub etag: Option<String>,
    /// Version identifier assigned by S3 when bucket versioning is enabled.
    pub version_id: Option<String>,
    /// Expiration metadata returned by S3, when a lifecycle rule applies.
    pub expiration: Option<String>,
}
