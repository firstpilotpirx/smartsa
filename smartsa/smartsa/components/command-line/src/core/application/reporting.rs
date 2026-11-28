use std::collections::BTreeMap;
use std::time::Duration;

use super::run_failure::RunFailure;
use crate::core::domain::call_line::CallLine;
use crate::core::domain::finding::Finding;

/// What the report of a finished check shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one independent output switch"
)]
pub struct ReportInput {
    pub mode: String,
    pub files: u64,
    pub pieces: u64,
    pub rules: u64,
    pub model: String,
    pub findings: Vec<Finding>,
    pub calls: u64,
    pub cache_hits: u64,
    pub unchecked: u64,
    pub duration: Duration,
    /// `settings.fail_on` as written.
    pub fail_on: String,
    /// `settings.color` as written.
    pub color: String,
    pub env: BTreeMap<String, String>,
    pub stdout_is_terminal: bool,
    pub quiet: bool,
    pub verbose: bool,
    pub calls_made: Vec<CallLine>,
}

/// A written report and whether its findings fail the run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WrittenReport {
    pub text: String,
    pub fails: bool,
}

/// The progress of the checks on the error stream.
pub trait ProgressSteps {
    fn start(&mut self, total: u64);
    fn step(&mut self, rule: &str, path: &str);
    fn finish(&mut self);
}

/// The port to the report writer.
pub trait Reporting {
    /// The progress, drawn only when `stderr_is_terminal`.
    fn progress(&self, stderr_is_terminal: bool) -> Box<dyn ProgressSteps>;

    /// Writes the report of a finished check.
    ///
    /// # Errors
    ///
    /// When the report cannot be written.
    fn write(&self, input: &ReportInput) -> Result<WrittenReport, RunFailure>;
}
