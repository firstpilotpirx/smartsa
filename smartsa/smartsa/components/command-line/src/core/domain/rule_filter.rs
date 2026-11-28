use super::language_filter::LanguageFilter;
use super::line_limit::LineLimit;

/// A rule as the rule selection reads it: its filters and its cost.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleFilter {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// The settings text of the scope: `method`, `class`, `file` or `diff`.
    pub scope: String,
    /// The rule's own size limit; `None` uses the shared one.
    pub lines: Option<LineLimit>,
    pub votes: u32,
    pub language_sets: Vec<LanguageFilter>,
}
