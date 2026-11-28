use super::language_set_spec::LanguageSetSpec;
use super::line_limit_spec::LineLimitSpec;

/// One rule as the selector reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSpec {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// `method`, `class`, `file` or `diff`.
    pub scope: String,
    /// `None` takes the shared limit of the request.
    pub lines: Option<LineLimitSpec>,
    pub votes: u32,
    pub language_sets: Vec<LanguageSetSpec>,
}
