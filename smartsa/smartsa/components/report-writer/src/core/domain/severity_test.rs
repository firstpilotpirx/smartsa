use super::Severity;

#[test]
fn hint_is_below_warning_below_error() {
    assert!(Severity::Hint < Severity::Warning);
    assert!(Severity::Warning < Severity::Error);
}

#[test]
fn names_each_severity() {
    assert_eq!(Severity::Hint.as_str(), "hint");
    assert_eq!(Severity::Warning.as_str(), "warning");
    assert_eq!(Severity::Error.as_str(), "error");
}
