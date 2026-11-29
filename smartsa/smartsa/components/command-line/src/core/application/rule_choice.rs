use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_filter::RuleFilter;

/// The turned-on rules of a run and the shared size limit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleChoice {
    /// The rules the settings turn on, in their order; each one runs.
    pub rules: Vec<RuleFilter>,
    /// The shared size limit, `settings.lines`.
    pub lines: LineLimit,
}
