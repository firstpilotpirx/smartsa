use super::severity::Severity;

/// A violation that held up, at a line and column of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule_id: String,
    pub rule_name: String,
    pub severity: Severity,
    pub path: String,
    pub line: u32,
    pub column: u32,
    /// The package, class and function of the piece; empty when none.
    pub place: String,
    pub quote: String,
    pub reason: String,
    /// The other piece of a two-file pair; `None` for a one-piece rule.
    pub pair: Option<PairPlace>,
}

/// Where the other piece of a two-file pair is: its path, first line and name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairPlace {
    pub path: String,
    pub line: u32,
    pub name: String,
}
