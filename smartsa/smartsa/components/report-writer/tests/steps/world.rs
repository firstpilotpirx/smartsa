use report_writer::{FailOn, Finding, ReportExit, Severity};

/// Which infra a target runs the scenarios on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The gateway and the core, no real writer needed.
    Slice,
    /// The gateway with its real writers.
    Component,
}

/// One scenario: the findings of a finished check, the failure level and
/// the result.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct ReportWorld {
    #[allow(dead_code, reason = "later scenarios pick their infra by level")]
    level: Level,
    pub findings: Vec<Finding>,
    pub fail_on: FailOn,
    pub exit: Option<ReportExit>,
}

impl ReportWorld {
    fn new() -> Self {
        Self {
            level: crate::LEVEL,
            findings: Vec::new(),
            fail_on: FailOn::Error,
            exit: None,
        }
    }

    /// Adds one invented finding of the given severity.
    pub fn add_finding(&mut self, severity: Severity) {
        let line = u32::try_from(self.findings.len()).expect("few findings") * 10 + 1;
        self.findings.push(Finding {
            path: "src/auth/login.rs".to_owned(),
            line,
            column: 5,
            severity,
            rule_id: "N01".to_owned(),
            rule_name: "Query method with a side effect".to_owned(),
            quote: "fn is_valid(&mut self)".to_owned(),
            reason: "the name promises a check, but the method also resets the counter"
                .to_owned(),
        });
    }
}
