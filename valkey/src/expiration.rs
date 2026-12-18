/// When a key or hash field expires.
///
/// `T` is a [`Duration`](std::time::Duration) when you ask how long is left, and a
/// [`SystemTime`](std::time::SystemTime) when you ask for the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expiration<T> {
    /// There is no such key or field.
    Missing,
    /// It exists, and never expires.
    Never,
    /// It exists, and expires then.
    Expires(T),
}
