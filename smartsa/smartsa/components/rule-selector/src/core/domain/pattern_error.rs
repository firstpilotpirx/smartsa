/// A rule's regex or path glob that does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternError {
    pub rule: String,
    /// The key path of the pattern, `rules.N01.language_sets[0].name_regex`.
    pub key: String,
    /// The compiler's one-line reason.
    pub detail: String,
}

impl PatternError {
    /// The text after `error: `.
    #[must_use]
    pub fn text(&self) -> String {
        format!(
            "rule {} has a pattern that does not compile at {}: {}",
            self.rule, self.key, self.detail
        )
    }

    /// The text after `hint: `.
    #[must_use]
    pub fn hint(&self) -> String {
        format!(
            "fix {} in the settings file: a regex in Rust regex syntax, a path glob where * stays in one folder and ** crosses folders",
            self.key
        )
    }
}

#[cfg(test)]
#[path = "pattern_error_test.rs"]
mod pattern_error_test;
