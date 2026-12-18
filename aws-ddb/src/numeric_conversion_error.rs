/// An error occurred while converting from an AttributeValue to a numeric type.
#[derive(Debug, thiserror::Error)]
pub enum NumericConversionError {
    /// The AttributeValue was not of the expected type.
    #[error("Attribute was not of expected type. Expected: {expected}, Actual: {actual}")]
    WrongType {
        /// The expected AttributeValue type.
        expected: String,
        /// The actual AttributeValue type.
        actual: String,
    },
    /// Failed to parse an integer value.
    #[error("ParseInt error: {cause}")]
    ParseInt {
        /// The underlying parse error.
        #[from]
        cause: std::num::ParseIntError,
    },
}
