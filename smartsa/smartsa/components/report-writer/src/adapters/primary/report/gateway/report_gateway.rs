use crate::core::application::decide_exit::decide_exit;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::report_exit::ReportExit;

/// The entry point other components call to report a finished check.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReportGateway;

impl ReportGateway {
    /// The exit of a finished check by the failure level.
    #[must_use]
    pub fn exit(findings: &[Finding], fail_on: FailOn) -> ReportExit {
        decide_exit(findings, fail_on)
    }
}
