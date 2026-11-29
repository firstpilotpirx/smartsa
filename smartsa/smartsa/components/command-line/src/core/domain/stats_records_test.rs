use std::time::Duration;

use super::{RunFacts, stats_records, with_no_pair};
use crate::core::domain::call_line::{Answer, CallKind, CallLine};
use crate::core::domain::decision::Decision;
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::{NoPair, Pairing};
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::scope::Scope;

fn facts() -> RunFacts {
    RunFacts {
        time: "2026-11-29T10:15:00Z".to_owned(),
        version: "0.14.0".to_owned(),
        commit: Some("0f10bfb".to_owned()),
        mode: "last commit 0f10bfb".to_owned(),
        model: "stub-model".to_owned(),
    }
}

fn piece(name: &str, first_line: u32, last_line: u32) -> Piece {
    Piece {
        path: "src/user/store.go".to_owned(),
        language: "go".to_owned(),
        scope: Scope::Method,
        name: name.to_owned(),
        text: String::new(),
        first_line,
        last_line,
        changed_lines: Vec::new(),
        facts: PieceFacts::default(),
        before: None,
        message: None,
        short: None,
    }
}

fn decision(piece: usize, rule: &str, result: &str) -> Decision {
    Decision {
        piece,
        rule_id: rule.to_owned(),
        result: result.to_owned(),
    }
}

fn call(line: u32, kind: CallKind, answer: Option<Answer>) -> CallLine {
    CallLine {
        rule_id: "P01".to_owned(),
        path: "src/user/store.go".to_owned(),
        line,
        kind,
        answer,
    }
}

#[test]
fn an_asked_pair_takes_the_answer_and_the_call_time() {
    let records = stats_records(
        &facts(),
        &[piece("GetUser", 3, 9)],
        &[decision(0, "P01", "asked")],
        &[call(
            3,
            CallKind::Took(Duration::from_millis(1234)),
            Some(Answer::Violation),
        )],
    );
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record.time, "2026-11-29T10:15:00Z");
    assert_eq!(record.commit.as_deref(), Some("0f10bfb"));
    assert_eq!(record.mode, "last commit 0f10bfb");
    assert_eq!(record.model, "stub-model");
    assert_eq!(record.file, "src/user/store.go");
    assert_eq!(record.piece, "GetUser");
    assert_eq!(record.scope, "method");
    assert_eq!(record.language, "go");
    assert_eq!((record.first_line, record.last_line), (3, 9));
    assert_eq!(record.rule, "P01");
    assert_eq!(record.result, "asked");
    assert_eq!(record.answer.as_deref(), Some("violation"));
    assert!(!record.cached);
    assert_eq!(record.ms, Some(1234));
}

#[test]
fn a_cached_pair_is_cached_with_no_call_time() {
    let records = stats_records(
        &facts(),
        &[piece("GetUser", 3, 9)],
        &[decision(0, "P01", "asked")],
        &[call(3, CallKind::Cached, Some(Answer::Ok))],
    );
    assert_eq!(records[0].answer.as_deref(), Some("ok"));
    assert!(records[0].cached);
    assert_eq!(records[0].ms, None);
}

#[test]
fn an_unchecked_pair_is_failed() {
    let records = stats_records(
        &facts(),
        &[piece("GetUser", 3, 9)],
        &[decision(0, "P01", "asked")],
        &[call(3, CallKind::Unchecked, None)],
    );
    assert_eq!(records[0].answer.as_deref(), Some("failed"));
    assert!(!records[0].cached);
    assert_eq!(records[0].ms, None);
}

#[test]
fn a_turned_away_pair_has_no_answer_and_no_call_time() {
    let records = stats_records(
        &facts(),
        &[piece("GetUser", 3, 9), piece("SaveUser", 11, 20)],
        &[decision(1, "P01", "name_regex")],
        &[call(3, CallKind::Cached, Some(Answer::Ok))],
    );
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].piece, "SaveUser");
    assert_eq!(records[0].result, "name_regex");
    assert_eq!(records[0].answer, None);
    assert!(!records[0].cached);
    assert_eq!(records[0].ms, None);
}

#[test]
fn each_asked_pair_finds_the_call_of_its_own_piece() {
    let records = stats_records(
        &facts(),
        &[piece("GetUser", 3, 9), piece("GetName", 11, 20)],
        &[decision(0, "P01", "asked"), decision(1, "P01", "asked")],
        &[
            call(11, CallKind::Cached, Some(Answer::Ok)),
            call(
                3,
                CallKind::Took(Duration::from_millis(5)),
                Some(Answer::Violation),
            ),
        ],
    );
    assert_eq!(records[0].answer.as_deref(), Some("violation"));
    assert_eq!(records[1].answer.as_deref(), Some("ok"));
    assert!(records[1].cached);
}

fn pair(piece: usize, rule: &str, pairing: Option<Pairing>) -> Pair {
    Pair {
        piece,
        rule_id: rule.to_owned(),
        rule_name: String::new(),
        votes: 1,
        pairing,
        short: false,
    }
}

#[test]
fn a_two_file_pair_with_no_pair_piece_has_the_result_no_pair() {
    let decisions = with_no_pair(
        vec![
            decision(0, "T90", "asked"),
            decision(1, "T90", "asked"),
            decision(1, "P01", "asked"),
            decision(2, "T90", "name_regex"),
        ],
        &[
            pair(0, "T90", Some(Pairing::Missing(NoPair::NoPairFile))),
            pair(
                1,
                "T90",
                Some(Pairing::Found(Box::new(piece("Total", 3, 9)))),
            ),
            pair(1, "P01", None),
        ],
    );
    let results: Vec<&str> = decisions.iter().map(|d| d.result.as_str()).collect();
    assert_eq!(results, ["no_pair", "asked", "asked", "name_regex"]);
}

#[test]
fn a_no_pair_record_holds_no_answer() {
    let records = stats_records(
        &facts(),
        &[piece("TestTotal", 3, 9)],
        &[decision(0, "T90", "no_pair")],
        &[],
    );
    assert_eq!(records[0].result, "no_pair");
    assert_eq!(records[0].answer, None);
    assert_eq!(records[0].ms, None);
}
