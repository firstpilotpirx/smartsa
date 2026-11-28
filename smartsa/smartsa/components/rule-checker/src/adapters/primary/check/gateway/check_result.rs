use crate::core::application::check_pairs::PairCall;
use crate::core::domain::finding::Finding;

/// The result of a check, with the warnings to show on the error stream.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckResult {
    /// In pair order.
    pub findings: Vec<Finding>,
    /// Requests sent to the model, retries included.
    pub calls: u64,
    pub cache_hits: u64,
    pub unchecked: u64,
    /// In pair order.
    pub per_pair: Vec<PairCall>,
    /// Texts without the `warning:` prefix, e.g. a cache that cannot be used.
    pub warnings: Vec<String>,
}
