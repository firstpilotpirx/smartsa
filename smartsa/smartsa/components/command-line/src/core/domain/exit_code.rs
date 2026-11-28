/// How a run ends, as the process exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExitCode {
    /// No finding at or above the failure level.
    #[default]
    Passed,
    /// A finding at or above the failure level.
    Findings,
    /// The run failed: a bad option, a bad setting.
    Failed,
}

impl ExitCode {
    /// The process exit code.
    #[must_use]
    pub fn code(self) -> u8 {
        match self {
            Self::Passed => 0,
            Self::Findings => 1,
            Self::Failed => 2,
        }
    }
}

#[cfg(test)]
#[path = "exit_code_test.rs"]
mod exit_code_test;
