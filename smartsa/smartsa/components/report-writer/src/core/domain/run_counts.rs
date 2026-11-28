/// The model call counts of a finished check, for the summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunCounts {
    /// Model calls made or answered from the cache.
    pub calls: u64,
    /// Calls answered from the cache.
    pub cache_hits: u64,
    /// Rule and piece pairs left unchecked.
    pub unchecked: u64,
}
