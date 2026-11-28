use crate::core::domain::pattern_error::PatternError;

/// Why the rules could not be compiled, as the `error:` and `hint:` texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectError {
    text: String,
    hint: String,
}

impl SelectError {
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

impl From<PatternError> for SelectError {
    fn from(error: PatternError) -> Self {
        Self {
            text: error.text(),
            hint: error.hint(),
        }
    }
}
