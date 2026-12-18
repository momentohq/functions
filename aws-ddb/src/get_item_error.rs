use crate::DynamoDBError;

/// An error occurred while using the extracting get_item wrapper.
#[derive(Debug, thiserror::Error)]
pub enum GetItemError<TError> {
    /// An error occurred when calling the provided TryFrom implementation.
    #[error("Failed to convert the item.")]
    TryFrom {
        /// The underlying error.
        cause: TError,
    },
    /// An error occurred when calling DynamoDB.
    #[error(transparent)]
    Dynamo {
        /// The underlying error.
        #[from]
        cause: DynamoDBError,
    },
}
