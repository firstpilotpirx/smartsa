use crate::core::domain::config_error::ConfigError;

/// Why the settings could not be loaded, as the `error:` and `hint:` texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError {
    text: String,
    hint: String,
}

impl SettingsError {
    /// The text after `error: `.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text after `hint: `.
    #[must_use]
    pub fn hint(&self) -> &str {
        &self.hint
    }
}

impl From<ConfigError> for SettingsError {
    fn from(error: ConfigError) -> Self {
        Self {
            text: error.text(),
            hint: error.hint(),
        }
    }
}
