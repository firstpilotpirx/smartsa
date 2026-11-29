use serde_json::{Value, json};

use super::json_line;
use crate::core::domain::stats_record::StatsRecord;

fn asked() -> StatsRecord {
    StatsRecord {
        time: "2026-11-29T10:15:00Z".to_owned(),
        version: "0.14.0".to_owned(),
        commit: Some("0f10bfb".to_owned()),
        mode: "last commit 0f10bfb".to_owned(),
        model: "stub-model".to_owned(),
        file: "src/user/store.go".to_owned(),
        piece: "GetUser".to_owned(),
        scope: "method".to_owned(),
        language: "go".to_owned(),
        first_line: 3,
        last_line: 9,
        rule: "P01".to_owned(),
        result: "asked".to_owned(),
        answer: Some("violation".to_owned()),
        cached: false,
        ms: Some(1234),
    }
}

fn parsed(record: &StatsRecord) -> Value {
    let line = json_line(record);
    assert!(!line.contains('\n'), "{line:?} spans lines");
    serde_json::from_str(&line).unwrap_or_else(|error| panic!("{line:?}: {error}"))
}

#[test]
fn an_asked_record_holds_every_field() {
    assert_eq!(
        parsed(&asked()),
        json!({
            "time": "2026-11-29T10:15:00Z",
            "version": "0.14.0",
            "commit": "0f10bfb",
            "mode": "last commit 0f10bfb",
            "model": "stub-model",
            "file": "src/user/store.go",
            "piece": "GetUser",
            "scope": "method",
            "language": "go",
            "lines": "3-9",
            "rule": "P01",
            "result": "asked",
            "answer": "violation",
            "cached": false,
            "ms": 1234
        })
    );
}

#[test]
fn a_turned_away_record_holds_nulls() {
    let record = StatsRecord {
        commit: None,
        result: "name_regex".to_owned(),
        answer: None,
        ms: None,
        ..asked()
    };
    let value = parsed(&record);
    assert_eq!(value["commit"], Value::Null);
    assert_eq!(value["result"], "name_regex");
    assert_eq!(value["answer"], Value::Null);
    assert_eq!(value["cached"], false);
    assert_eq!(value["ms"], Value::Null);
}

#[test]
fn a_cached_record_has_no_call_time() {
    let record = StatsRecord {
        answer: Some("ok".to_owned()),
        cached: true,
        ms: None,
        ..asked()
    };
    let value = parsed(&record);
    assert_eq!(value["answer"], "ok");
    assert_eq!(value["cached"], true);
    assert_eq!(value["ms"], Value::Null);
}

#[test]
fn a_path_with_quotes_stays_one_line_of_valid_json() {
    let record = StatsRecord {
        file: "src/a \"b\"\n.go".to_owned(),
        ..asked()
    };
    assert_eq!(parsed(&record)["file"], "src/a \"b\"\n.go");
}
