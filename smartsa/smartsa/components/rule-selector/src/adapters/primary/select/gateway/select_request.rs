use super::line_limit_spec::LineLimitSpec;
use super::rule_spec::RuleSpec;

/// The turned-on rules of the run and the shared size limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectRequest {
    /// The rules the settings turn on, in their order; every one is paired.
    pub rules: Vec<RuleSpec>,
    /// `settings.lines`, for a rule without its own limit.
    pub lines: LineLimitSpec,
}
