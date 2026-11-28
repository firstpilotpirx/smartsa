use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::report_exit::ReportExit;

/// The exit of a check: `Findings` when its worst finding is at or above
/// the failure level, else `Passed`.
#[must_use]
pub fn decide_exit(findings: &[Finding], fail_on: FailOn) -> ReportExit {
    let worst = findings.iter().map(|finding| finding.severity).max();
    match (worst, fail_on.threshold()) {
        (Some(worst), Some(threshold)) if worst >= threshold => ReportExit::Findings,
        _ => ReportExit::Passed,
    }
}

#[cfg(test)]
#[path = "decide_exit_test.rs"]
mod decide_exit_test;
