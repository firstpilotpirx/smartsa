//! The JSON Lines stats file adapter against a real temporary folder.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: a failed step is a panic"
)]

use command_line::JsonLinesStatsLog;
use command_line::core::application::stats_log::StatsLog;
use command_line::core::domain::stats_record::StatsRecord;

fn record(rule: &str) -> StatsRecord {
    StatsRecord {
        time: "2026-11-29T10:15:00Z".to_owned(),
        version: "0.14.0".to_owned(),
        mode: "last commit".to_owned(),
        model: "stub-model".to_owned(),
        file: "src/user/store.go".to_owned(),
        piece: "GetUser".to_owned(),
        scope: "method".to_owned(),
        language: "go".to_owned(),
        first_line: 3,
        last_line: 9,
        rule: rule.to_owned(),
        result: "asked".to_owned(),
        answer: Some("ok".to_owned()),
        ms: Some(10),
        ..StatsRecord::default()
    }
}

fn rules_in(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| {
            let value: serde_json::Value =
                serde_json::from_str(line).unwrap_or_else(|error| panic!("{line:?}: {error}"));
            value["rule"].as_str().expect("a rule id").to_owned()
        })
        .collect()
}

#[test]
fn two_appends_keep_both_runs_lines_and_create_the_folder() {
    let dir = tempfile::tempdir().expect("temp folder");
    let path = dir.path().join(".smartsa/stats/2026-11.jsonl");
    let log = JsonLinesStatsLog::new();

    log.append(&path, &[record("P01"), record("P02")])
        .expect("first append");
    log.append(&path, &[record("P03")]).expect("second append");

    let text = std::fs::read_to_string(&path).expect("the stats file");
    assert!(text.ends_with('\n'), "{text:?}");
    assert_eq!(rules_in(&text), ["P01", "P02", "P03"], "{text}");
}

#[test]
fn a_folder_that_is_a_plain_file_gives_the_reason() {
    let dir = tempfile::tempdir().expect("temp folder");
    let blocked = dir.path().join("stats");
    std::fs::write(&blocked, "").expect("a plain file");

    let result = JsonLinesStatsLog::new().append(&blocked.join("2026-11.jsonl"), &[record("P01")]);

    assert!(result.is_err_and(|reason| !reason.is_empty()));
}
