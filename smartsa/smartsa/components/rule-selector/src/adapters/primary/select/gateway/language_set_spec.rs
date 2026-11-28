/// One language set of a rule, its patterns as written in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LanguageSetSpec {
    /// Config language ids: `go`, `java`, `python`, `rust`, `typescript`.
    pub languages: Vec<String>,
    /// File globs; `None` or empty is any file of these languages.
    pub paths: Option<Vec<String>>,
    pub name_regex: Option<String>,
    pub body_regex: Option<String>,
    pub skip_if_regex: Option<String>,
}
