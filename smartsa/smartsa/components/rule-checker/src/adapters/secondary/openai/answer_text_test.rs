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
        })
    );
}

#[test]
fn an_object_without_the_flag_is_unreadable() {
    assert_eq!(read_answer(r#"{"line": 3}"#), Err(CallError::Unreadable));
}

#[test]
fn braces_in_the_wrong_order_are_unreadable() {
    assert_eq!(read_answer("} no object {"), Err(CallError::Unreadable));
}
