use super::read_answer;
use crate::core::domain::answer::Answer;
use crate::core::domain::call_error::CallError;

#[test]
fn a_bare_fence_is_stripped() {
    assert_eq!(
        read_answer("```\n{\"violation\": false}\n```"),
        Ok(Answer::default())
    );
}

#[test]
fn null_fields_read_as_absent() {
    assert_eq!(
        read_answer(r#"{"violation": true, "line": null, "quote": null, "reason": "r"}"#),
        Ok(Answer {
            violation: true,
            line: None,
            quote: None,
            reason: Some("r".to_owned()),
            piece: None,
        })
    );
}

fn piece_of(text: &str) -> Option<u32> {
    read_answer(text)
        .map(|answer| answer.piece)
        .unwrap_or(Some(0))
}

#[test]
fn a_piece_number_is_read() {
    assert_eq!(piece_of(r#"{"violation": true, "piece": 2}"#), Some(2));
}

#[test]
fn a_piece_as_a_numeric_string_is_read() {
    assert_eq!(piece_of(r#"{"violation": true, "piece": "2"}"#), Some(2));
}

#[test]
fn another_piece_value_reads_as_none() {
    assert_eq!(piece_of(r#"{"violation": true, "piece": "test"}"#), None);
    assert_eq!(piece_of(r#"{"violation": true, "piece": [1]}"#), None);
}

#[test]
fn a_missing_piece_reads_as_none() {
    assert_eq!(piece_of(r#"{"violation": true}"#), None);
}

#[test]
fn an_object_without_the_flag_is_unreadable() {
    assert_eq!(read_answer(r#"{"line": 3}"#), Err(CallError::Unreadable));
}

#[test]
fn braces_in_the_wrong_order_are_unreadable() {
    assert_eq!(read_answer("} no object {"), Err(CallError::Unreadable));
}
