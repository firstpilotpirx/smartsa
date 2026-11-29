use super::run_failure::RunFailure;
use crate::core::domain::dry_run_listing::DryRunListing;
use crate::core::domain::exit_code::ExitCode;

/// What a run gives back: its exit code, its standard output, the dry run
/// listing (printed by the command line), the report, the warnings for the
/// error stream, its failure.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunOutcome {
    pub exit: ExitCode,
    pub stdout: String,
    pub listing: Option<DryRunListing>,
    /// The text report of a check, for the standard output.
    pub report: String,
    /// Texts without the `warning:` prefix, for the error stream.
    pub warnings: Vec<String>,
    /// Texts without the `note:` prefix, for the error stream.
    pub notes: Vec<String>,
    pub failure: Option<RunFailure>,
}
