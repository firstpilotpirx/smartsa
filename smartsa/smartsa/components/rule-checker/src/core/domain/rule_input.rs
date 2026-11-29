use super::example::Example;
use super::severity::Severity;

/// A rule as the checker needs it; `examples` are those of the language set
/// that holds the piece's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleInput {
    pub id: String,
    pub name: String,
    pub severity: Severity,
    pub votes: u32,
    pub quote_required: bool,
    /// A finding on a line the diff did not change is kept even when only
    /// changed lines are reported.
    pub report_unchanged_lines: bool,
    pub question: String,
    pub violation_if: Vec<String>,
    pub not_violation: Vec<String>,
    pub examples: Vec<Example>,
}
