use std::collections::BTreeMap;
use std::time::Duration;

use report_writer::{
    Call, ColorChoice, FailOn, Finding, ReportExit, ReportGateway, ReportRequest, RunCounts,
    RunFacts, Severity, Verbosity,
};

/// Which infra a target runs the scenarios on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The gateway and the core, no real writer needed.
    Slice,
    /// The gateway with its real writers.
    Component,
}

/// One scenario: the facts and findings of a finished check, the failure
/// level and the result.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct ReportWorld {
    #[allow(dead_code, reason = "later scenarios pick their infra by level")]
    level: Level,
    pub facts: RunFacts,
    pub findings: Vec<Finding>,
    pub counts: RunCounts,
    pub duration: Duration,
    pub fail_on: FailOn,
    pub color: ColorChoice,
    pub env: BTreeMap<String, String>,
    pub stdout_is_terminal: bool,
    pub verbosity: Verbosity,
    pub calls: Vec<Call>,
    pub exit: Option<ReportExit>,
    /// The written report text.
    pub output: Option<String>,
}

impl ReportWorld {
    fn new() -> Self {
        Self {
            level: crate::LEVEL,
            facts: RunFacts {
                version: "0.2.0".to_owned(),
                mode: "main...feat/login".to_owned(),
                files: 12,
                pieces: 34,
                rules: 10,
                model: "qwen2.5-coder-14b-instruct-mlx".to_owned(),
            },
            findings: Vec::new(),
            counts: RunCounts {
                calls: 200,
                cache_hits: 0,
                unchecked: 0,
            },
            duration: Duration::from_secs(108),
            fail_on: FailOn::Error,
            color: ColorChoice::Auto,
            env: BTreeMap::new(),
            stdout_is_terminal: false,
            verbosity: Verbosity::Normal,
            calls: Vec::new(),
            exit: None,
            output: None,
        }
    }

    /// Adds one invented finding of the given severity.
    pub fn add_finding(&mut self, severity: Severity) {
        let line = u32::try_from(self.findings.len()).expect("few findings") * 10 + 1;
        self.add_finding_at(
            "src/auth/login.rs",
            (line, 5),
            severity,
            ("N01", "Query method with a side effect"),
            "fn is_valid(&mut self)",
            "the name promises a check, but the method also resets the counter",
        );
    }

    /// Adds one invented finding at `path` and (line, column).
    pub fn add_finding_at(
        &mut self,
        path: &str,
        (line, column): (u32, u32),
        severity: Severity,
        (rule_id, rule_name): (&str, &str),
        quote: &str,
        reason: &str,
    ) {
        self.findings.push(Finding {
            path: path.to_owned(),
            line,
            column,
            severity,
            rule_id: rule_id.to_owned(),
            rule_name: rule_name.to_owned(),
            quote: quote.to_owned(),
            reason: reason.to_owned(),
            place: String::new(),
            pair: None,
        });
    }

    /// Writes the report through the gateway into a byte buffer.
    pub fn write(&mut self) {
        let request = ReportRequest {
            facts: self.facts.clone(),
            findings: self.findings.clone(),
            counts: self.counts,
            duration: self.duration,
            fail_on: self.fail_on,
            color: self.color,
            env: self.env.clone(),
            stdout_is_terminal: self.stdout_is_terminal,
            verbosity: self.verbosity,
            calls: self.calls.clone(),
        };
        let mut buffer = Vec::new();
        let exit = ReportGateway::write(&request, &mut buffer).expect("the report was written");
        self.exit = Some(exit);
        self.output = Some(String::from_utf8(buffer).expect("the report is UTF-8"));
    }

    /// The lines of the written report.
    pub fn lines(&self) -> Vec<&str> {
        self.output
            .as_deref()
            .expect("the report was written")
            .lines()
            .collect()
    }
}
