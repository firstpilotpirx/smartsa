use super::run_failure::RunFailure;
use crate::core::domain::dry_run_listing::DryRunListing;
use crate::core::domain::exit_code::ExitCode;

/// What a run gives back: its exit code, its standard output, the dry run
/// listing (printed by the command line), its failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    pub exit: ExitCode,
    pub stdout: String,
    pub listing: Option<DryRunListing>,
    pub failure: Option<RunFailure>,
}
