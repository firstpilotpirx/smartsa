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
}
