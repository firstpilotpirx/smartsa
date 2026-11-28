use config_loader::FailOn;

/// The values of the failure-level option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum FailOnArg {
    Error,
    Warning,
    Hint,
    Never,
}

impl FailOnArg {
    /// The settings value this option value sets.
    #[must_use]
    pub fn to_fail_on(self) -> FailOn {
        match self {
            Self::Error => FailOn::Error,
            Self::Warning => FailOn::Warning,
            Self::Hint => FailOn::Hint,
            Self::Never => FailOn::Never,
        }
    }
}

#[cfg(test)]
#[path = "fail_on_arg_test.rs"]
mod fail_on_arg_test;
