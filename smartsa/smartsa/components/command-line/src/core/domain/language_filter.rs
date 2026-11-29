use super::rule_example::RuleExample;

/// One language set of a rule: its languages, paths, regexes and examples.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LanguageFilter {
    pub languages: Vec<String>,
    /// File globs; `None` is any file of these languages.
    pub paths: Option<Vec<String>>,
    pub name_regex: Option<String>,
    pub body_regex: Option<String>,
    pub skip_if_regex: Option<String>,
    /// Pair path patterns of a two-file rule; `None` uses the built-in candidates.
    pub pair_paths: Option<Vec<String>>,
    pub examples: Vec<RuleExample>,
}
