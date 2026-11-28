use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_filter::RuleFilter;

/// The rules of a run and the user's choice among them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleChoice {
    /// Every rule, in file order.
    pub rules: Vec<RuleFilter>,
    /// The shared size limit, `settings.lines`.
    pub lines: LineLimit,
    /// Only these rules run, when any is named.
    pub only_rules: Vec<String>,
    /// These rules do not run.
    pub skip_rules: Vec<String>,
}
