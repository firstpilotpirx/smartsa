use crate::core::domain::language_set::LanguageSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule::Rule;

/// The lower and upper number of lines of a piece, as another component reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineLimitView {
    pub min: u32,
    pub max: u32,
}

/// The per-language part of a rule, as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageSetView {
    pub languages: Vec<String>,
    /// File globs; `None` is any file of these languages.
    pub paths: Option<Vec<String>>,
    pub name_regex: Option<String>,
    pub body_regex: Option<String>,
    pub skip_if_regex: Option<String>,
}

/// One rule, as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleView {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// The scope as the settings file writes it: `method`, `class`, `file`, `diff`.
    pub scope: String,
    /// The rule's own size limit; `None` uses the shared one.
    pub lines: Option<LineLimitView>,
    pub votes: u32,
    pub language_sets: Vec<LanguageSetView>,
}

impl From<LineLimit> for LineLimitView {
    fn from(limit: LineLimit) -> Self {
        Self {
            min: limit.min,
            max: limit.max,
        }
    }
}

impl From<&LanguageSet> for LanguageSetView {
    fn from(set: &LanguageSet) -> Self {
        Self {
            languages: set.languages.clone(),
            paths: set.paths.clone(),
            name_regex: set.name_regex.clone(),
            body_regex: set.body_regex.clone(),
            skip_if_regex: set.skip_if_regex.clone(),
        }
    }
}

impl From<&Rule> for RuleView {
    fn from(rule: &Rule) -> Self {
        Self {
            id: rule.id.clone(),
            name: rule.name.clone(),
            enabled: rule.enabled,
            scope: rule.scope.as_str().to_owned(),
            lines: rule.lines.map(LineLimitView::from),
            votes: rule.votes,
            language_sets: rule
                .language_sets
                .iter()
                .map(LanguageSetView::from)
                .collect(),
        }
    }
}
