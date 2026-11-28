/// One named flag that sets a settings key, as another component passes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsFlag {
    /// The flag as the user wrote it, e.g. `--llm-retries`.
    pub flag: String,
    /// The key path it sets, e.g. `settings.llm_retries`.
    pub key: String,
    /// The value as YAML text.
    pub value: String,
}
