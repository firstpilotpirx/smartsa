use super::FailOn;

#[test]
fn each_value_reads_as_the_file_writes_it() {
    let texts: Vec<&str> = FailOn::ALL.iter().map(|v| v.as_str()).collect();
    assert_eq!(texts, ["error", "warning", "hint", "never"]);
}

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in FailOn::ALL {
        assert_eq!(FailOn::parse(value.as_str()), Some(value));
    }
    assert_eq!(FailOn::parse("hint"), Some(FailOn::Hint));
}

#[test]
fn parse_refuses_any_other_text() {
    assert_eq!(FailOn::parse("fatal"), None);
    assert_eq!(FailOn::parse("Error"), None);
}

#[test]
fn allowed_lists_every_text_in_order() {
    assert_eq!(FailOn::allowed(), ["error", "warning", "hint", "never"]);
}
