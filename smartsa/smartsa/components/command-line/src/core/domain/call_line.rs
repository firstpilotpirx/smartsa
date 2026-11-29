use std::time::Duration;

/// How a pair got its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// Asked; the time its calls took.
    Took(Duration),
    Cached,
    Unchecked,
}

/// One pair's line in the verbose call list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLine {
    pub rule_id: String,
    pub path: String,
    /// The piece's first line.
    pub line: u32,
    pub kind: CallKind,
    /// The model's answer after the vote, or the cached one; `None` when the
    /// pair stayed unchecked.
    pub answer: Option<Answer>,
}

/// The model's answer to one pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Violation,
    Ok,
}
