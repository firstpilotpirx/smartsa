use super::run_command::RunCommand;
use super::run_outcome::RunOutcome;

/// Use case: run one check.
#[cfg_attr(test, mockall::automock)]
pub trait CheckRun {
    fn run(&self, command: &RunCommand) -> RunOutcome;
}
