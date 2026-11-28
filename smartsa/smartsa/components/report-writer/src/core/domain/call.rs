use std::time::Duration;

/// How one model call of a rule on a piece ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallOutcome {
    /// The model answered after this long.
    Took(Duration),
    /// The answer came from the cache.
    Cached,
    /// The pair stayed unchecked.
    Unchecked,
}

/// One model call: the rule, the piece's file and first line, and how it
/// ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub rule_id: String,
    pub path: String,
    pub line: u32,
    pub outcome: CallOutcome,
}
