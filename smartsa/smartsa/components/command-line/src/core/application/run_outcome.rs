use super::run_failure::RunFailure;
use crate::core::domain::exit_code::ExitCode;

/// What a run gives back: its exit code, its standard output, its failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    pub exit: ExitCode,
    pub stdout: String,
    pub failure: Option<RunFailure>,
}
