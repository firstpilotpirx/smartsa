use std::time::Duration;

use super::{ReportContent, layout};
use crate::core::domain::{
    call::{Call, CallOutcome},
    fail_on::FailOn,
    finding::{Finding, PairPlace},
    run_counts::RunCounts,
    run_facts::RunFacts,
    severity::Severity,
    span::Role,
    verbosity::Verbosity,
};

fn facts() -> RunFacts {
    RunFacts {
        version: "0.2.0".into(),
        mode: "main...feat/login".into(),
        files: 2,
        pieces: 3,
        rules: 1,
        model: "m".into(),
    }
}

fn finding(path: &str, line: u32, severity: Severity) -> Finding {
    Finding {
        path: path.into(),
        line,
        column: 3,
        severity,
        rule_id: "N01".into(),
        rule_name: "A rule".into(),
        quote: "code".into(),
        reason: "why".into(),
        place: String::new(),
        pair: None,
    }
}

fn paired(path: &str, line: u32) -> Finding {
    Finding {
        quote: "inv.Total()".into(),
        reason: "the test calls Total but never checks the sum it returns".into(),
        pair: Some(PairPlace {
            path: "billing/invoice.go".into(),
            line: 22,
            name: "Total".into(),
        }),
        ..finding(path, line, Severity::Error)
    }
}

#[test]
fn a_finding_in_the_test_shows_the_tested_method() {
    let lines = text(&[paired("billing/invoice_test.go", 14)], counts(0, 0));
    let head = lines
        .iter()
        .position(|l| l.starts_with("  14:3"))
        .unwrap_or_else(|| panic!("no finding in:\n{}", lines.join("\n")));
    assert_eq!(
        lines[head + 1..head + 4],
        [
            "        inv.Total()",
            "        → the test calls Total but never checks the sum it returns",
            "        ↔ billing/invoice.go:22  Total",
        ]
    );
}

#[test]
fn the_pair_line_is_dim() {
    let facts = facts();
    let findings = [paired("billing/invoice_test.go", 14)];
    let content = ReportContent {
        facts: &facts,
        findings: &findings,
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: true,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    let report = layout(&content);
    let pair = report
        .lines
        .iter()
        .flatten()
        .find(|span| span.text.starts_with('↔'))
        .unwrap_or_else(|| panic!("no pair span in:\n{}", report.lines_text().join("\n")));
    assert_eq!(pair.role, Role::Dim);
}

#[test]
fn a_one_piece_finding_has_no_pair_line() {
    let lines = text(&[finding("a.rs", 7, Severity::Error)], counts(0, 0));
    let head = lines
        .iter()
        .position(|l| l.starts_with("  7:3"))
        .unwrap_or_else(|| panic!("no finding in:\n{}", lines.join("\n")));
    assert_eq!(lines[head + 3], "", "{}", lines.join("\n"));
    assert!(
        !lines.iter().any(|l| l.contains('↔')),
        "{}",
        lines.join("\n")
    );
}

fn placed(path: &str, line: u32, place: &str) -> Finding {
    Finding {
        place: place.into(),
        ..finding(path, line, Severity::Error)
    }
}

fn first_line_of<'a>(lines: &'a [String], position: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.starts_with(&format!("  {position}")))
        .unwrap_or_else(|| panic!("no finding at {position} in:\n{}", lines.join("\n")))
}

#[test]
fn a_finding_shows_its_place() {
    let findings = [
        placed(
            "src/main/java/com/acme/billing/Order.java",
            43,
            "com.acme.billing.Order.total",
        ),
        placed("src/billing/order.rs", 17, "billing::order::Order::total"),
    ];
    let lines = text(&findings, counts(0, 0));
    assert_eq!(
        first_line_of(&lines, "43:3"),
        "  43:3  [error]  N01  A rule  in com.acme.billing.Order.total"
    );
    assert_eq!(
        first_line_of(&lines, "17:3"),
        "  17:3  [error]  N01  A rule  in billing::order::Order::total"
    );
}

#[test]
fn the_place_is_dim() {
    let facts = facts();
    let findings = [placed("a.java", 7, "com.acme.billing.Order.total")];
    let content = ReportContent {
        facts: &facts,
        findings: &findings,
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: true,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    let report = layout(&content);
    let place = report
        .lines
        .iter()
        .flatten()
        .find(|span| span.text.contains("com.acme.billing.Order.total"))
        .unwrap_or_else(|| panic!("no place span in:\n{}", report.lines_text().join("\n")));
    assert_eq!(place.role, Role::Dim);
}

#[test]
fn a_file_finding_shows_its_package_only() {
    let lines = text(&[placed("a.java", 7, "com.acme.billing")], counts(0, 0));
    assert_eq!(
        first_line_of(&lines, "7:3"),
        "  7:3  [error]  N01  A rule  in com.acme.billing"
    );
}

#[test]
fn no_place_shows_nothing() {
    let lines = text(&[finding("a.rs", 7, Severity::Error)], counts(0, 0));
    assert_eq!(first_line_of(&lines, "7:3"), "  7:3  [error]  N01  A rule");
}

fn text(findings: &[Finding], counts: RunCounts) -> Vec<String> {
    let facts = facts();
    let content = ReportContent {
        facts: &facts,
        findings,
        counts,
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: false,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    layout(&content).lines_text()
}

fn counts(cache_hits: u64, unchecked: u64) -> RunCounts {
    RunCounts {
        calls: 5,
        cache_hits,
        unchecked,
    }
}

#[test]
fn positions_are_aligned() {
    let findings = [
        finding("a.rs", 7, Severity::Error),
        finding("b.rs", 142, Severity::Hint),
    ];
    let lines = text(&findings, counts(0, 0));
    let columns: Vec<usize> = lines
        .iter()
        .filter(|l| l.starts_with("  ") && l.contains('['))
        .map(|l| l.find('[').unwrap_or(0))
        .collect();
    assert_eq!(
        columns.len(),
        2,
        "two finding lines in:\n{}",
        lines.join("\n")
    );
    assert_eq!(
        columns[0],
        columns[1],
        "severities not aligned:\n{}",
        lines.join("\n")
    );
}

#[test]
fn a_clean_check_shows_the_no_findings_line() {
    let facts = RunFacts {
        version: "0.2.0".into(),
        mode: "main...feat/login".into(),
        files: 12,
        pieces: 34,
        rules: 10,
        model: "qwen2.5-coder-14b-instruct-mlx".into(),
    };
    let content = ReportContent {
        facts: &facts,
        findings: &[],
        counts: RunCounts {
            calls: 200,
            cache_hits: 0,
            unchecked: 0,
        },
        duration: Duration::from_secs(108),
        fail_on: FailOn::Error,
        color: false,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    let separator = "─".repeat(60);
    assert_eq!(
        layout(&content).lines_text(),
        vec![
            "SmartSA 0.2.0 · main...feat/login · 12 files · 34 pieces · 10 rules · qwen2.5-coder-14b-instruct-mlx",
            "",
            "[ok] no findings in 34 pieces",
            "",
            separator.as_str(),
            "[error] 0 errors   [warn] 0 warnings   [hint] 0 hints     0 files · 200 calls · 1m48s",
            "exit 0: no finding at or above error (--fail-on error)",
        ]
    );
}

#[test]
fn one_piece_is_singular() {
    let facts = RunFacts {
        pieces: 1,
        ..facts()
    };
    let content = ReportContent {
        facts: &facts,
        findings: &[],
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: false,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    let lines = layout(&content).lines_text();
    assert_eq!(lines[2], "[ok] no findings in 1 piece");
}

#[test]
fn nothing_cached_and_nothing_unchecked_is_left_out() {
    let lines = text(&[finding("a.rs", 7, Severity::Error)], counts(0, 0));
    let summary = lines
        .iter()
        .find(|l| l.contains(" calls"))
        .unwrap_or_else(|| panic!("no summary in:\n{}", lines.join("\n")));
    assert!(!summary.contains("cached"), "{summary}");
    assert!(!summary.contains("unchecked"), "{summary}");
    assert!(summary.ends_with("1 file · 5 calls · 48s"), "{summary}");
}

#[test]
fn colour_shows_symbols() {
    let facts = facts();
    let findings = [
        finding("a.rs", 7, Severity::Error),
        finding("a.rs", 8, Severity::Warning),
    ];
    let content = ReportContent {
        facts: &facts,
        findings: &findings,
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: true,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    let lines = layout(&content).lines_text();
    assert_eq!(lines[3], "  7:3  ✗ error    N01  A rule");
    assert_eq!(lines[6], "  8:3  ⚠ warning  N01  A rule");
    assert!(
        lines[11].starts_with("✗ 1 error   ⚠ 1 warning   ● 0 hints     "),
        "{}",
        lines[11]
    );
}

#[test]
fn colour_marks_a_clean_check_with_a_tick() {
    let facts = facts();
    let content = ReportContent {
        facts: &facts,
        findings: &[],
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: true,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    assert_eq!(
        layout(&content).lines_text()[2],
        "✓ no findings in 3 pieces"
    );
}

fn call(rule_id: &str, path: &str, line: u32, outcome: CallOutcome) -> Call {
    Call {
        rule_id: rule_id.into(),
        path: path.into(),
        line,
        outcome,
    }
}

fn with_verbosity(findings: &[Finding], verbosity: Verbosity, calls: &[Call]) -> Vec<String> {
    let facts = facts();
    let content = ReportContent {
        facts: &facts,
        findings,
        counts: counts(0, 0),
        duration: Duration::from_secs(48),
        fail_on: FailOn::Error,
        color: false,
        verbosity,
        calls,
    };
    layout(&content).lines_text()
}

#[test]
fn quiet_prints_the_summary_only() {
    let lines = with_verbosity(
        &[finding("a.rs", 7, Severity::Error)],
        Verbosity::Quiet,
        &[],
    );
    assert_eq!(
        lines,
        vec!["[error] 1 error   [warn] 0 warnings   [hint] 0 hints     1 file · 5 calls · 48s"]
    );
}

#[test]
fn verbose_lists_the_calls_before_the_separator() {
    let calls = [
        call(
            "N01",
            "src/auth/login.rs",
            40,
            CallOutcome::Took(Duration::from_millis(1200)),
        ),
        call("C06", "src/auth/login.rs", 80, CallOutcome::Cached),
        call(
            "U02",
            "src/billing/invoice.go",
            10,
            CallOutcome::Took(Duration::from_millis(900)),
        ),
        call("D01", "src/billing/invoice.go", 10, CallOutcome::Unchecked),
    ];
    let lines = with_verbosity(&[], Verbosity::Verbose, &calls);
    let separator = "─".repeat(60);
    assert_eq!(
        lines[3..10],
        [
            "",
            "calls",
            "  N01  src/auth/login.rs:40       1.2s",
            "  C06  src/auth/login.rs:80       cached",
            "  U02  src/billing/invoice.go:10  0.9s",
            "  D01  src/billing/invoice.go:10  unchecked",
            "",
        ]
    );
    assert_eq!(lines[10], separator);
}

#[test]
fn normal_mode_lists_no_calls() {
    let calls = [call("N01", "a.rs", 1, CallOutcome::Cached)];
    let lines = with_verbosity(&[], Verbosity::Normal, &calls);
    assert!(!lines.iter().any(|l| l == "calls"), "{}", lines.join("\n"));
}

fn exit_line(findings: &[Finding], fail_on: FailOn) -> String {
    let facts = facts();
    let content = ReportContent {
        facts: &facts,
        findings,
        counts: counts(0, 0),
        duration: Duration::from_secs(1),
        fail_on,
        color: false,
        verbosity: Verbosity::Normal,
        calls: &[],
    };
    layout(&content).lines_text().pop().unwrap_or_default()
}

#[test]
fn exit_lines_follow_the_mock_table() {
    let warning = [finding("a.rs", 1, Severity::Warning)];
    let hint = [finding("a.rs", 1, Severity::Hint)];
    let error = [finding("a.rs", 1, Severity::Error)];
    let rows = [
        (
            &warning[..],
            FailOn::Warning,
            "exit 1: a warning finding (--fail-on warning)",
        ),
        (
            &warning[..],
            FailOn::Error,
            "exit 0: no finding at or above error (--fail-on error)",
        ),
        (
            &hint[..],
            FailOn::Hint,
            "exit 1: a hint finding (--fail-on hint)",
        ),
        (&error[..], FailOn::Never, "exit 0: --fail-on never"),
        (
            &error[..],
            FailOn::Error,
            "exit 1: an error finding (--fail-on error)",
        ),
    ];
    for (findings, fail_on, want) in rows {
        assert_eq!(exit_line(findings, fail_on), want);
    }
}
