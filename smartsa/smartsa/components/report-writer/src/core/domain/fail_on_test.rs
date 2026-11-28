use super::FailOn;
use crate::core::domain::severity::Severity;

#[test]
fn the_default_level_is_error() {
    assert_eq!(FailOn::default(), FailOn::Error);
}

#[test]
fn never_has_no_threshold() {
    assert_eq!(FailOn::Never.threshold(), None);
}

#[test]
fn each_level_maps_to_its_severity() {
    assert_eq!(FailOn::Error.threshold(), Some(Severity::Error));
    assert_eq!(FailOn::Warning.threshold(), Some(Severity::Warning));
    assert_eq!(FailOn::Hint.threshold(), Some(Severity::Hint));
}

#[test]
fn names_each_level_as_the_option_writes_it() {
    assert_eq!(FailOn::Error.as_str(), "error");
    assert_eq!(FailOn::Warning.as_str(), "warning");
    assert_eq!(FailOn::Hint.as_str(), "hint");
    assert_eq!(FailOn::Never.as_str(), "never");
}
