use super::language_filter::LanguageFilter;
use super::line_limit::LineLimit;
use super::rule_prompt::RulePrompt;

/// A rule as the run reads it: its filters and cost for the rule selection,
/// its severity and prompt for the check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleFilter {
    pub id: String,
    pub name: String,
    /// The severity as the settings file writes it: `error`, `warning`, `hint`.
    pub severity: String,
    /// The settings text of the scope: `method`, `change`, `class`, `file` or
    /// `diff`.
    pub scope: String,
    /// The rule's own size limit; `None` uses the shared one.
    pub lines: Option<LineLimit>,
    pub votes: u32,
    pub quote_required: bool,
    /// The rule is paired only with a piece that has a commit message.
    pub needs_message: bool,
    /// The model may report a line the change did not touch.
    pub report_unchanged_lines: bool,
    /// The pair kind as the rule file writes it (`tested_code`); `None` is a one-piece rule.
    pub pair: Option<String>,
    pub prompt: RulePrompt,
    pub language_sets: Vec<LanguageFilter>,
}
