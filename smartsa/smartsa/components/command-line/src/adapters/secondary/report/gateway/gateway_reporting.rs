use report_writer::{
    Call, CallOutcome, ColorChoice, FailOn, Finding, PairPlace, ProgressHandle, ReportExit,
    ReportGateway, ReportRequest, RunCounts, RunFacts, Severity, Verbosity,
};

use crate::core::application::reporting::{ProgressSteps, ReportInput, Reporting, WrittenReport};
use crate::core::application::run_failure::RunFailure;
use crate::core::domain::call_line::{CallKind, CallLine};
use crate::core::domain::finding::Finding as RunFinding;

/// The report and progress of the Report writer's gateway.
#[derive(Debug, Clone, Copy, Default)]
pub struct GatewayReporting;

impl GatewayReporting {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

struct HandleSteps(ProgressHandle);

impl ProgressSteps for HandleSteps {
    fn start(&mut self, total: u64) {
        self.0.start(total);
    }

    fn step(&mut self, rule: &str, path: &str) {
        self.0.step(rule, path);
    }

    fn finish(&mut self) {
        self.0.finish();
    }
}

impl Reporting for GatewayReporting {
    fn progress(&self, stderr_is_terminal: bool) -> Box<dyn ProgressSteps> {
        Box::new(HandleSteps(ReportGateway::progress(stderr_is_terminal)))
    }

    fn write(&self, input: &ReportInput) -> Result<WrittenReport, RunFailure> {
        let mut buffer = Vec::new();
        let exit = ReportGateway::write(&request(input), &mut buffer).map_err(|_| RunFailure {
            text: "cannot write the report".to_owned(),
            hint: "check that the standard output can be written".to_owned(),
        })?;
        Ok(WrittenReport {
            text: String::from_utf8_lossy(&buffer).into_owned(),
            fails: exit == ReportExit::Findings,
        })
    }
}

fn request(input: &ReportInput) -> ReportRequest {
    ReportRequest {
        facts: RunFacts {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            mode: input.mode.clone(),
            files: input.files,
            pieces: input.pieces,
            rules: input.rules,
            model: input.model.clone(),
        },
        findings: input.findings.iter().map(finding).collect(),
        counts: RunCounts {
            calls: input.calls,
            cache_hits: input.cache_hits,
            unchecked: input.unchecked,
        },
        duration: input.duration,
        fail_on: fail_on(&input.fail_on),
        color: color(&input.color),
        env: input.env.clone(),
        stdout_is_terminal: input.stdout_is_terminal,
        verbosity: if input.quiet {
            Verbosity::Quiet
        } else if input.verbose {
            Verbosity::Verbose
        } else {
            Verbosity::Normal
        },
        calls: input.calls_made.iter().map(call).collect(),
    }
}

fn severity(text: &str) -> Severity {
    match text {
        "warning" => Severity::Warning,
        "hint" => Severity::Hint,
        _ => Severity::Error,
    }
}

fn fail_on(text: &str) -> FailOn {
    match text {
        "warning" => FailOn::Warning,
        "hint" => FailOn::Hint,
        "never" => FailOn::Never,
        _ => FailOn::Error,
    }
}

fn color(text: &str) -> ColorChoice {
    match text {
        "always" => ColorChoice::Always,
        "never" => ColorChoice::Never,
        _ => ColorChoice::Auto,
    }
}

fn finding(finding: &RunFinding) -> Finding {
    Finding {
        path: finding.path.clone(),
        line: finding.line,
        column: finding.column,
        severity: severity(&finding.severity),
        rule_id: finding.rule_id.clone(),
        rule_name: finding.rule_name.clone(),
        quote: finding.quote.clone(),
        reason: finding.reason.clone(),
        place: finding.place.clone(),
        pair: finding.pair.as_ref().map(|pair| PairPlace {
            path: pair.path.clone(),
            line: pair.line,
            name: pair.name.clone(),
        }),
    }
}

fn call(line: &CallLine) -> Call {
    Call {
        rule_id: line.rule_id.clone(),
        path: line.path.clone(),
        line: line.line,
        outcome: match line.kind {
            CallKind::Took(took) => CallOutcome::Took(took),
            CallKind::Cached => CallOutcome::Cached,
            CallKind::Unchecked => CallOutcome::Unchecked,
        },
    }
}
