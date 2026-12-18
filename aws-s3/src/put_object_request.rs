use momento_functions_bytes::encoding::Encode;

/// A request to put an object into an S3 bucket.
///
/// Construct with [`PutObjectRequest::new`] and add user-defined metadata
/// via [`PutObjectRequest::with_metadata`] or
/// [`PutObjectRequest::with_metadata_entry`].
pub struct PutObjectRequest<TBody: Encode> {
    pub(crate) bucket: String,
    pub(crate) key: String,
    pub(crate) body: TBody,
    pub(crate) metadata: Vec<(String, String)>,
}

impl<TBody: Encode> PutObjectRequest<TBody> {
    /// Create a new put request with no metadata.
    pub fn new(bucket: impl Into<String>, key: impl Into<String>, body: TBody) -> Self {
        Self {
            bucket: bucket.into(),
            key: key.into(),
            body,
            metadata: Vec::new(),
        }
    }

    /// Attach user-defined metadata entries to the request.
    ///
    /// Entries are sent as `x-amz-meta-*` headers and stored alongside the
    /// object. Existing entries are preserved; duplicate keys are not merged.
    pub fn with_metadata<TKey, TValue>(
        mut self,
        metadata: impl IntoIterator<Item = (TKey, TValue)>,
    ) -> Self
    where
        TKey: Into<String>,
        TValue: Into<String>,
    {
        self.metadata
            .extend(metadata.into_iter().map(|(k, v)| (k.into(), v.into())));
        self
    }

    /// Attach a single user-defined metadata entry to the request.
    pub fn with_metadata_entry(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.push((key.into(), value.into()));
        self
    }
}
