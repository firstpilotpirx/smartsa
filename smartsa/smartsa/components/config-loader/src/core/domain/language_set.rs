use super::example::Example;

/// The per-language part of a rule: its languages, paths, regexes and examples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageSet {
    pub languages: Vec<String>,
    /// File globs; `None` is any file of these languages.
    pub paths: Option<Vec<String>>,
    pub name_regex: Option<String>,
    pub body_regex: Option<String>,
    pub skip_if_regex: Option<String>,
    pub examples: Vec<Example>,
}
