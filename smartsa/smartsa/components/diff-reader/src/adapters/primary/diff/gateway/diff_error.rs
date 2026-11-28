use crate::core::domain::diff_failure::DiffFailure;

/// Why the changes could not be read, as the `error:` and `hint:` texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffError {
    text: String,
    hint: String,
}

impl DiffError {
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

impl From<DiffFailure> for DiffError {
    fn from(failure: DiffFailure) -> Self {
        Self {
            text: failure.text,
            hint: failure.hint,
        }
    }
}
