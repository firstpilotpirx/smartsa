/// Why one call to the model gave no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallError {
    /// A timeout or a server error: the call may be tried again.
    Retryable,
    /// The server answered, but with no readable answer.
    Unreadable,
    /// The server cannot be reached.
    Unreachable,
}
