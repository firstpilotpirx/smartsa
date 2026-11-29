//! The secondary report gateway against the real Report writer gateway,
//! writing into a string.
#![allow(clippy::expect_used, reason = "test code: a failed step is a panic")]

use std::time::Duration;

use command_line::GatewayReporting;
use command_line::core::application::reporting::{ReportInput, Reporting};
use command_line::core::domain::finding::Finding;

fn input() -> ReportInput {
    ReportInput {
        mode: "main...feat/login".to_owned(),
        files: 1,
        pieces: 2,
        rules: 1,
        model: "stub-model".to_owned(),
        findings: vec![Finding {
            path: "src/Shop.java".to_owned(),
            line: 11,
            column: 5,
            severity: "error".to_owned(),
            rule_id: "N01".to_owned(),
            rule_name: "Query method with a side effect".to_owned(),
            place: String::new(),
            quote: "count = 0;".to_owned(),
            reason: "the check resets the counter".to_owned(),
            pair: None,
        }],
        calls: 2,
        duration: Duration::from_secs(3),
        fail_on: "error".to_owned(),
        color: "never".to_owned(),
        ..ReportInput::default()
    }
}

#[test]
fn a_report_with_one_error_is_written_and_fails_the_run() {
    let written = GatewayReporting::new()
        .write(&input())
        .expect("the report was written");

    let text = &written.text;
    let header = text.lines().next().expect("a header line");
    assert!(header.starts_with("SmartSA "), "header: {header}");
    assert!(header.contains("main...feat/login"), "header: {header}");
    assert!(header.contains("stub-model"), "header: {header}");
    assert!(text.contains("src/Shop.java\n"), "report:\n{text}");
    assert!(
        text.contains("11:5  [error]  N01  Query method with a side effect"),
        "report:\n{text}"
    );
    assert!(text.contains("count = 0;"), "report:\n{text}");
    assert!(
        text.contains("→ the check resets the counter"),
        "report:\n{text}"
    );
    assert!(text.contains("[error] 1 error"), "report:\n{text}");
    assert!(text.contains("2 calls"), "report:\n{text}");
    assert!(written.fails);
}

#[test]
fn a_report_with_no_finding_passes_the_run() {
    let written = GatewayReporting::new()
        .write(&ReportInput {
            findings: Vec::new(),
            ..input()
        })
        .expect("the report was written");

    assert!(
        written.text.contains("no findings in 2 pieces"),
        "report:\n{}",
        written.text
    );
    assert!(!written.fails);
}
