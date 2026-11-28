/// How a reported check ends: passed, or failed by its findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportExit {
    /// No finding at or above the failure level.
    Passed,
    /// At least one finding at or above the failure level.
    Findings,
}

impl ReportExit {
    /// The process exit code: 0 for `Passed`, 1 for `Findings`.
    #[must_use]
    pub fn code(self) -> i32 {
        match self {
            Self::Passed => 0,
            Self::Findings => 1,
        }
    }
}

#[cfg(test)]
#[path = "report_exit_test.rs"]
mod report_exit_test;
