use super::severity::Severity;

/// One finding of a finished check: where it is, how serious, which rule
/// found it, the quoted code and the model's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub column: u32,
    pub severity: Severity,
    pub rule_id: String,
    pub rule_name: String,
    pub quote: String,
    pub reason: String,
}
