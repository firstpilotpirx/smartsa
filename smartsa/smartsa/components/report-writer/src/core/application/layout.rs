//! The text report as lines of spans: header, file blocks, separator,
//! summary and exit line.

use std::collections::BTreeMap;
use std::time::Duration;

use super::decide_exit::decide_exit;
use super::durations::{call_time, summary_time};
use crate::core::domain::call::{Call, CallOutcome};
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::report::{Line, Report};
use crate::core::domain::report_exit::ReportExit;
use crate::core::domain::run_counts::RunCounts;
use crate::core::domain::run_facts::RunFacts;
use crate::core::domain::severity::Severity;
use crate::core::domain::span::{Role, Span};
use crate::core::domain::verbosity::Verbosity;

const INDENT: &str = "  ";
const GAP: usize = 2;
const SEPARATOR_WIDTH: usize = 60;
const SEVERITIES: [Severity; 3] = [Severity::Error, Severity::Warning, Severity::Hint];

/// Everything the text report shows of a finished check.
#[derive(Debug, Clone, Copy)]
pub struct ReportContent<'a> {
    pub facts: &'a RunFacts,
    pub findings: &'a [Finding],
    pub counts: RunCounts,
    pub duration: Duration,
    pub fail_on: FailOn,
    /// Whether the writer colours the report: then the marks are symbols.
    pub color: bool,
    pub verbosity: Verbosity,
    /// Every model call, listed in verbose mode.
    pub calls: &'a [Call],
}

/// The severity mark: a symbol with colour, a bracketed word without.
fn severity_mark(severity: Severity, color: bool) -> &'static str {
    match (severity, color) {
        (Severity::Error, true) => "✗",
        (Severity::Warning, true) => "⚠",
        (Severity::Hint, true) => "●",
        (Severity::Error, false) => "[error]",
        (Severity::Warning, false) => "[warn]",
        (Severity::Hint, false) => "[hint]",
    }
}

/// The severity of a finding line: the symbol and the word with colour,
/// the bracketed word alone without.
fn severity_label(severity: Severity, color: bool) -> String {
    let mark = severity_mark(severity, color);
    if color {
        format!("{mark} {}", severity.as_str())
    } else {
        mark.to_owned()
    }
}

fn ok_mark(color: bool) -> &'static str {
    if color { "✓" } else { "[ok]" }
}

fn plural(count: u64, word: &str) -> String {
    if count == 1 {
        format!("{count} {word}")
    } else {
        format!("{count} {word}s")
    }
}

fn padded(text: &str, width: usize) -> String {
    let len = text.chars().count();
    format!("{text}{}", " ".repeat(width.saturating_sub(len)))
}

fn position(finding: &Finding) -> String {
    format!("{}:{}", finding.line, finding.column)
}

fn header(facts: &RunFacts) -> Line {
    vec![
        Span::new(format!("SmartSA {}", facts.version), Role::HeaderName),
        Span::new(
            format!(
                " · {} · {} · {} · {} · {}",
                facts.mode,
                plural(facts.files, "file"),
                plural(facts.pieces, "piece"),
                plural(facts.rules, "rule"),
                facts.model
            ),
            Role::Dim,
        ),
    ]
}

/// The column widths shared by every finding of the report.
struct Widths {
    position: usize,
    severity: usize,
}

impl Widths {
    fn of(findings: &[Finding], color: bool) -> Self {
        let position = findings
            .iter()
            .map(|f| position(f).chars().count())
            .max()
            .unwrap_or(0);
        let severity = SEVERITIES
            .iter()
            .map(|s| severity_label(*s, color).chars().count())
            .max()
            .unwrap_or(0);
        Self {
            position: position + GAP,
            severity: severity + GAP,
        }
    }

    fn detail_indent(&self) -> String {
        format!("{INDENT}{}", " ".repeat(self.position))
    }
}

/// The first line of a finding: position, severity, rule id and name, then
/// `  in <place>` (dim) when the finding has a place.
fn finding_head(finding: &Finding, widths: &Widths, color: bool) -> Line {
    let label = severity_label(finding.severity, color);
    let mut line = vec![
        Span::new(INDENT, Role::Plain),
        Span::new(padded(&position(finding), widths.position), Role::Position),
        Span::new(label.clone(), Role::Severity(finding.severity)),
        Span::new(
            " ".repeat(widths.severity - label.chars().count()),
            Role::Plain,
        ),
        Span::new(finding.rule_id.clone(), Role::RuleId),
        Span::new(format!("  {}", finding.rule_name), Role::Plain),
    ];
    if !finding.place.is_empty() {
        line.push(Span::new("  in ", Role::Plain));
        line.push(Span::new(finding.place.clone(), Role::Dim));
    }
    line
}

/// The lines of a finding: its head, quote and reason, then for a two-file
/// rule `↔ <path>:<line>  <name>` (dim) of the other piece of its pair.
fn finding_lines(finding: &Finding, widths: &Widths, color: bool) -> Vec<Line> {
    let indent = widths.detail_indent();
    let mut lines = vec![
        finding_head(finding, widths, color),
        vec![
            Span::new(indent.clone(), Role::Plain),
            Span::new(finding.quote.clone(), Role::Quote),
        ],
        vec![
            Span::new(indent.clone(), Role::Plain),
            Span::new(format!("→ {}", finding.reason), Role::Reason),
        ],
    ];
    if let Some(pair) = &finding.pair {
        lines.push(vec![
            Span::new(indent, Role::Plain),
            Span::new(
                format!("↔ {}:{}  {}", pair.path, pair.line, pair.name),
                Role::Dim,
            ),
        ]);
    }
    lines
}

/// Findings grouped by path in path order, each group in line and column
/// order.
fn by_file(findings: &[Finding]) -> BTreeMap<&str, Vec<&Finding>> {
    let mut files: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for finding in findings {
        files
            .entry(finding.path.as_str())
            .or_default()
            .push(finding);
    }
    for group in files.values_mut() {
        group.sort_by_key(|f| (f.line, f.column));
    }
    files
}

fn summary(content: &ReportContent<'_>, files: usize) -> Line {
    let mut line = Vec::new();
    for (index, severity) in SEVERITIES.into_iter().enumerate() {
        if index > 0 {
            line.push(Span::new("   ", Role::Plain));
        }
        let count = content
            .findings
            .iter()
            .filter(|f| f.severity == severity)
            .count();
        line.push(Span::new(
            format!(
                "{} {}",
                severity_mark(severity, content.color),
                plural(count as u64, severity.as_str())
            ),
            Role::Severity(severity),
        ));
    }
    let mut facts = vec![
        plural(files as u64, "file"),
        plural(content.counts.calls, "call"),
    ];
    if content.counts.cache_hits > 0 {
        facts.push(format!("{} cached", content.counts.cache_hits));
    }
    if content.counts.unchecked > 0 {
        facts.push(format!("{} unchecked", content.counts.unchecked));
    }
    facts.push(summary_time(content.duration));
    line.push(Span::new("     ", Role::Plain));
    line.push(Span::new(facts.join(" · "), Role::Dim));
    line
}

fn article(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "an",
        Severity::Warning | Severity::Hint => "a",
    }
}

fn exit_line(content: &ReportContent<'_>) -> Line {
    let level = content.fail_on.as_str();
    let worst = content.findings.iter().map(|f| f.severity).max();
    match (decide_exit(content.findings, content.fail_on), worst) {
        (ReportExit::Findings, Some(worst)) => vec![
            Span::new("exit 1", Role::ExitFail),
            Span::new(
                format!(
                    ": {} {} finding (--fail-on {level})",
                    article(worst),
                    worst.as_str()
                ),
                Role::Dim,
            ),
        ],
        _ if content.fail_on == FailOn::Never => vec![
            Span::new("exit 0", Role::ExitPass),
            Span::new(": --fail-on never", Role::Dim),
        ],
        _ => vec![
            Span::new("exit 0", Role::ExitPass),
            Span::new(
                format!(": no finding at or above {level} (--fail-on {level})"),
                Role::Dim,
            ),
        ],
    }
}

/// The line of a check with no finding: the ok mark and the piece count.
fn no_findings(facts: &RunFacts, color: bool) -> Line {
    vec![
        Span::new(ok_mark(color), Role::Ok),
        Span::new(
            format!(" no findings in {}", plural(facts.pieces, "piece")),
            Role::Ok,
        ),
    ]
}

fn call_place(call: &Call) -> String {
    format!("{}:{}", call.path, call.line)
}

/// The verbose `calls` block: one line per model call with its rule, the
/// piece's `file:line`, then its time, `cached` or `unchecked`.
fn calls_block(calls: &[Call]) -> Vec<Line> {
    let width = calls
        .iter()
        .map(|c| call_place(c).chars().count())
        .max()
        .unwrap_or(0)
        + GAP;
    let mut lines = vec![vec![Span::new("calls", Role::Dim)]];
    for call in calls {
        let outcome = match call.outcome {
            CallOutcome::Took(duration) => call_time(duration),
            CallOutcome::Cached => "cached".to_owned(),
            CallOutcome::Unchecked => "unchecked".to_owned(),
        };
        lines.push(vec![
            Span::new(INDENT, Role::Plain),
            Span::new(call.rule_id.clone(), Role::RuleId),
            Span::new(" ".repeat(GAP), Role::Plain),
            Span::new(
                format!("{}{outcome}", padded(&call_place(call), width)),
                Role::Dim,
            ),
        ]);
    }
    lines
}

/// Lays out the text report of a finished check.
#[must_use]
pub fn layout(content: &ReportContent<'_>) -> Report {
    let widths = Widths::of(content.findings, content.color);
    let files = by_file(content.findings);
    if content.verbosity == Verbosity::Quiet {
        return Report {
            lines: vec![summary(content, files.len())],
        };
    }
    let mut lines = vec![header(content.facts)];
    if files.is_empty() {
        lines.push(Vec::new());
        lines.push(no_findings(content.facts, content.color));
    }
    for (path, findings) in &files {
        lines.push(Vec::new());
        lines.push(vec![Span::new(*path, Role::Path)]);
        for finding in findings {
            lines.extend(finding_lines(finding, &widths, content.color));
        }
    }
    if content.verbosity == Verbosity::Verbose {
        lines.push(Vec::new());
        lines.extend(calls_block(content.calls));
    }
    lines.push(Vec::new());
    lines.push(vec![Span::new("─".repeat(SEPARATOR_WIDTH), Role::Dim)]);
    lines.push(summary(content, files.len()));
    lines.push(exit_line(content));
    Report { lines }
}

#[cfg(test)]
#[path = "layout_test.rs"]
mod layout_test;
