use super::Severity;

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in Severity::ALL {
        assert_eq!(Severity::parse(value.as_str()), Some(value));
    }
    assert_eq!(Severity::parse("fatal"), None);
}

#[test]
fn allowed_lists_error_warning_and_hint() {
    assert_eq!(Severity::allowed(), ["error", "warning", "hint"]);
}
