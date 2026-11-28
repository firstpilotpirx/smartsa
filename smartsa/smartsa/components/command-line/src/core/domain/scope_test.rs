use super::Scope;

#[test]
fn each_scope_reads_back_its_text() {
    for scope in [Scope::Diff, Scope::Method, Scope::Class, Scope::File] {
        assert_eq!(Scope::from_text(scope.as_str()), Some(scope));
    }
}

#[test]
fn an_unknown_text_is_no_scope() {
    assert_eq!(Scope::from_text("module"), None);
}

#[test]
fn scopes_sort_diff_method_class_file() {
    let mut scopes = vec![Scope::File, Scope::Class, Scope::Diff, Scope::Method];
    scopes.sort();
    assert_eq!(
        scopes,
        [Scope::Diff, Scope::Method, Scope::Class, Scope::File]
    );
}
