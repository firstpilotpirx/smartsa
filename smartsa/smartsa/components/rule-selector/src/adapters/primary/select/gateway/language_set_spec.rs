/// One language set of a rule, its patterns as written in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LanguageSetSpec {
    /// Settings language ids: `go`, `java`, `python`, `rust`, `typescript`,
    /// `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql`.
    pub languages: Vec<String>,
    /// File globs; `None` or empty is any file of these languages.
    pub paths: Option<Vec<String>>,
    pub name_regex: Option<String>,
    pub body_regex: Option<String>,
    pub skip_if_regex: Option<String>,
}
