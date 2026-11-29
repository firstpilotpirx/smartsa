use super::Scope;

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in Scope::ALL {
        assert_eq!(Scope::parse(value.as_str()), Some(value));
    }
    assert_eq!(Scope::parse("module"), None);
}

#[test]
fn allowed_lists_method_class_file_diff_and_change() {
    assert_eq!(
        Scope::allowed(),
        ["method", "class", "file", "diff", "change"]
    );
}
