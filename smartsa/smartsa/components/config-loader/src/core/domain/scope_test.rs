use super::Scope;

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in Scope::ALL {
        assert_eq!(Scope::parse(value.as_str()), Some(value));
    }
    assert_eq!(Scope::parse("module"), None);
}

#[test]
fn allowed_lists_every_scope() {
    assert_eq!(
        Scope::allowed(),
        [
            "method",
            "class",
            "file",
            "diff",
            "change",
            "class_change",
            "package"
        ]
    );
}
