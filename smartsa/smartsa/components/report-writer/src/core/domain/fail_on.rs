use super::severity::Severity;

/// The failure level: the lowest severity that fails the run, or `Never`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FailOn {
    #[default]
    Error,
    Warning,
    Hint,
    Never,
}

impl FailOn {
    /// The lowest severity that fails the run; `None` for `Never`.
    #[must_use]
    pub fn threshold(self) -> Option<Severity> {
        match self {
            Self::Error => Some(Severity::Error),
            Self::Warning => Some(Severity::Warning),
            Self::Hint => Some(Severity::Hint),
            Self::Never => None,
        }
    }

    /// The level as `--fail-on` writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Hint => "hint",
            Self::Never => "never",
        }
    }
}

#[cfg(test)]
#[path = "fail_on_test.rs"]
mod fail_on_test;
