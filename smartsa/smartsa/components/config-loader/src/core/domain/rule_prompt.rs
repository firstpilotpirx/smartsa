/// The question of a rule and what is and is not a violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulePrompt {
    pub question: String,
    pub violation_if: Vec<String>,
    pub not_violation: Vec<String>,
}
