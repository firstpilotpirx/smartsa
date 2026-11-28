/// One named command-line flag that sets a settings key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagEntry {
    /// The flag as the user wrote it, e.g. `--llm-retries`.
    pub flag: String,
    /// The key path it sets, e.g. `settings.llm_retries`.
    pub key: String,
    /// The value as YAML text.
    pub value: String,
}
