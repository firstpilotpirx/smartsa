use super::Scope;

const ALL: [Scope; 5] = [
    Scope::Diff,
    Scope::Method,
    Scope::Change,
    Scope::Class,
    Scope::File,
];

#[test]
fn each_scope_reads_back_its_text() {
    for scope in ALL {
        assert_eq!(Scope::from_text(scope.as_str()), Some(scope));
    }
}

#[test]
fn an_unknown_text_is_no_scope() {
    assert_eq!(Scope::from_text("module"), None);
}

#[test]
fn scopes_sort_diff_method_change_class_file() {
    let mut scopes = vec![
        Scope::File,
        Scope::Change,
        Scope::Class,
        Scope::Diff,
        Scope::Method,
    ];
    scopes.sort();
    assert_eq!(scopes, ALL);
}
