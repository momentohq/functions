/// An error occurred while converting from an AttributeValue to Bytes.
#[derive(Debug, thiserror::Error)]
pub enum BinaryConversionError {
    /// The AttributeValue was not of the expected type.
    #[error("Attribute was not of expected type. Expected: {expected}, Actual: {actual}")]
    WrongType {
        /// The expected AttributeValue type.
        expected: String,
        /// The actual AttributeValue type.
        actual: String,
    },
    /// The AttributeValue did not contain valid base64.
    #[error("Decode error: {cause}")]
    Decode {
        /// The underlying decode error.
        #[from]
        cause: base64::DecodeError,
    },
}
