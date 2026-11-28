/// The port to the time.
pub trait Clock {
    /// Now, in Unix seconds.
    fn now(&self) -> u64;
    /// A monotonic time in milliseconds, for how long calls take.
    fn millis(&self) -> u64;
}
