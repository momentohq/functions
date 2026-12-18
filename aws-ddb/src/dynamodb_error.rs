use crate::DdbError;

/// An error returned from a DynamoDB call.
#[derive(Debug, thiserror::Error)]
pub enum DynamoDBError {
    /// When calling DynamoDB, Items are serialized/deserialized to/from JSON.
    /// This error indicates that a failure occurred when doing so.
    #[error("Failed to serialize/deserialize host json: {cause}")]
    Json {
        /// The underlying (de)serialization error.
        #[from]
        cause: serde_json::error::Error,
    },
    /// The returned item failed partway through reading it from the host.
    #[error("Failed to read the item: {0}")]
    Body(std::io::Error),
    /// An error from the DynamoDB host interface.
    #[error(transparent)]
    Dynamo(#[from] DdbError),
}
