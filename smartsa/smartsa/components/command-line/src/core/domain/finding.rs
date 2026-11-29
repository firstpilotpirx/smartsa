/// A violation that held up, at a line and column of a file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub column: u32,
    /// `error`, `warning` or `hint`.
    pub severity: String,
    pub rule_id: String,
    pub rule_name: String,
    /// The package, class and function the finding stands in; may be empty.
    pub place: String,
    pub quote: String,
    pub reason: String,
    /// The other piece of a two-file finding's pair; `None` for a one-piece rule.
    pub pair: Option<FindingPair>,
}

/// The path, first line and name of the other piece of a two-file finding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FindingPair {
    pub path: String,
    pub line: u32,
    pub name: String,
}
