/// A settings value set by a named option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedSetting {
    /// The option, e.g. `--llm-retries`.
    pub flag: String,
    /// The settings key, e.g. `settings.llm_retries`.
    pub key: String,
    /// The value as YAML text.
    pub value: String,
}
