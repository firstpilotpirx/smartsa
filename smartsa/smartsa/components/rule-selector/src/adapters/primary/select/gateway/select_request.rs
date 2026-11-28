use super::line_limit_spec::LineLimitSpec;
use super::rule_spec::RuleSpec;

/// The rules and the run's choice of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectRequest {
    /// In file order.
    pub rules: Vec<RuleSpec>,
    /// `settings.lines`, for a rule without its own limit.
    pub lines: LineLimitSpec,
    /// The ids of `--rule`; empty is every rule.
    pub only_rules: Vec<String>,
    /// The ids of `--skip-rule`.
    pub skip_rules: Vec<String>,
}
