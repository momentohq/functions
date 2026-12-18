/// The response from a successful S3 get.
pub struct GetObjectResponse<TBody> {
    /// The decoded object body.
    pub body: TBody,
    /// User-defined metadata stored alongside the object, followed by
    /// `Content-Type` and `Content-Length` when S3 reports them.
    pub metadata: Vec<(String, String)>,
}
