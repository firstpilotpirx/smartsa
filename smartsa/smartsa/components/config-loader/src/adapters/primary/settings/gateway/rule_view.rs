use crate::core::domain::example::Example;
use crate::core::domain::language_set::LanguageSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule::Rule;
use crate::core::domain::rule_prompt::RulePrompt;

/// The lower and upper number of lines of a piece, as another component reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineLimitView {
    pub min: u32,
    pub max: u32,
}

/// One sample of code of a rule, as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleView {
    /// The verdict as the settings file writes it: `violation` or `ok`.
    pub verdict: String,
    pub code: String,
    pub quote: Option<String>,
    pub reason: Option<String>,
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
    /// Pair path patterns of a two-file rule; `None` uses the built-in candidates.
    pub pair_paths: Option<Vec<String>>,
    pub examples: Vec<ExampleView>,
}

/// The question of a rule and what is and is not a violation, as another
/// component reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulePromptView {
    pub question: String,
    pub violation_if: Vec<String>,
    pub not_violation: Vec<String>,
}

/// One rule, as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleView {
    pub id: String,
    pub name: String,
    /// The severity as the settings file writes it: `error`, `warning`, `hint`.
    pub severity: String,
    /// The scope as the settings file writes it: `method`, `class`, `file`, `diff`, `change`,
    /// `class_change`, `package`.
    pub scope: String,
    /// The rule's own size limit; `None` uses the shared one.
    pub lines: Option<LineLimitView>,
    pub votes: u32,
    pub quote_required: bool,
    /// The rule is paired only with a piece that has a commit message.
    pub needs_message: bool,
    /// A finding on an unchanged line is kept when only changed lines are reported.
    pub report_unchanged_lines: bool,
    /// The pair kind as the rule file writes it (`tested_code`); `None` is a one-piece rule.
    pub pair: Option<String>,
    pub prompt: RulePromptView,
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

impl From<&Example> for ExampleView {
    fn from(example: &Example) -> Self {
        Self {
            verdict: example.verdict.as_str().to_owned(),
            code: example.code.clone(),
            quote: example.quote.clone(),
            reason: example.reason.clone(),
        }
    }
}

impl From<&RulePrompt> for RulePromptView {
    fn from(prompt: &RulePrompt) -> Self {
        Self {
            question: prompt.question.clone(),
            violation_if: prompt.violation_if.clone(),
            not_violation: prompt.not_violation.clone(),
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
            pair_paths: set.pair_paths.clone(),
            examples: set.examples.iter().map(ExampleView::from).collect(),
        }
    }
}

impl From<&Rule> for RuleView {
    fn from(rule: &Rule) -> Self {
        Self {
            id: rule.id.clone(),
            name: rule.name.clone(),
            severity: rule.severity.as_str().to_owned(),
            scope: rule.scope.as_str().to_owned(),
            lines: rule.lines.map(LineLimitView::from),
            votes: rule.votes,
            quote_required: rule.quote_required,
            needs_message: rule.needs_message,
            report_unchanged_lines: rule.report_unchanged_lines,
            pair: rule.pair.map(|kind| kind.as_str().to_owned()),
            prompt: RulePromptView::from(&rule.prompt),
            language_sets: rule
                .language_sets
                .iter()
                .map(LanguageSetView::from)
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "rule_view_test.rs"]
mod rule_view_test;
