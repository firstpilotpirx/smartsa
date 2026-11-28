use super::json_string;

#[test]
fn plain_text_is_quoted() {
    assert_eq!(json_string("abc"), "\"abc\"");
}

#[test]
fn quotes_backslashes_and_newlines_are_escaped() {
    assert_eq!(
        json_string("a \"b\" \\ c\nd\te"),
        "\"a \\\"b\\\" \\\\ c\\nd\\te\""
    );
}

#[test]
fn other_control_characters_are_written_as_unicode_escapes() {
    assert_eq!(json_string("a\u{1}b"), "\"a\\u0001b\"");
}
