use super::decide_exit;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::report_exit::ReportExit;
use crate::core::domain::severity::Severity;

fn finding(severity: Severity) -> Finding {
    Finding {
        path: "src/a.rs".into(),
        line: 1,
        column: 1,
        severity,
        rule_id: "N01".into(),
        rule_name: "A rule".into(),
        quote: "code".into(),
        reason: "why".into(),
        place: String::new(),
        pair: None,
    }
}

#[test]
fn no_finding_passes_at_every_level() {
    for level in [FailOn::Error, FailOn::Warning, FailOn::Hint, FailOn::Never] {
        assert_eq!(decide_exit(&[], level), ReportExit::Passed);
    }
}

#[test]
fn the_worst_finding_decides() {
    let findings = [finding(Severity::Hint), finding(Severity::Error)];
    assert_eq!(decide_exit(&findings, FailOn::Error), ReportExit::Findings);
}

#[test]
fn a_finding_below_the_level_passes() {
    assert_eq!(
        decide_exit(&[finding(Severity::Hint)], FailOn::Warning),
        ReportExit::Passed
    );
}

#[test]
fn never_passes_an_error() {
    assert_eq!(
        decide_exit(&[finding(Severity::Error)], FailOn::Never),
        ReportExit::Passed
    );
}
