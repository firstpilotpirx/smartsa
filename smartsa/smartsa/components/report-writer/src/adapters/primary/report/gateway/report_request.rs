use std::time::Duration;

use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::run_counts::RunCounts;
use crate::core::domain::run_facts::RunFacts;

/// Everything the gateway needs to write the report of a finished check.
#[derive(Debug, Clone, Default)]
pub struct ReportRequest {
    pub facts: RunFacts,
    pub findings: Vec<Finding>,
    pub counts: RunCounts,
    pub duration: Duration,
    pub fail_on: FailOn,
}
