use std::collections::BTreeMap;
use std::time::Duration;

use crate::core::domain::call::Call;
use crate::core::domain::color_choice::ColorChoice;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::run_counts::RunCounts;
use crate::core::domain::run_facts::RunFacts;
use crate::core::domain::verbosity::Verbosity;

/// Everything the gateway needs to write the report of a finished check.
#[derive(Debug, Clone, Default)]
pub struct ReportRequest {
    pub facts: RunFacts,
    pub findings: Vec<Finding>,
    pub counts: RunCounts,
    pub duration: Duration,
    pub fail_on: FailOn,
    /// The merged colour setting (the no-colour option maps to `Never`).
    pub color: ColorChoice,
    /// The process environment, for `NO_COLOR`, `FORCE_COLOR` and `TERM`.
    pub env: BTreeMap<String, String>,
    pub stdout_is_terminal: bool,
    pub verbosity: Verbosity,
    /// Every model call, listed in verbose mode.
    pub calls: Vec<Call>,
}
