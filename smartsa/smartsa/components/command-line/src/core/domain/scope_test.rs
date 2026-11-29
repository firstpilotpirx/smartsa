use super::Scope;

const ALL: [Scope; 7] = [
    Scope::Diff,
    Scope::Method,
    Scope::Change,
    Scope::Class,
    Scope::ClassChange,
    Scope::File,
    Scope::Package,
];

#[test]
fn each_scope_reads_back_its_text() {
    for scope in ALL {
        assert_eq!(Scope::from_text(scope.as_str()), Some(scope));
    }
}

#[test]
fn the_new_scopes_have_their_settings_text() {
    assert_eq!(Scope::from_text("class_change"), Some(Scope::ClassChange));
    assert_eq!(Scope::from_text("package"), Some(Scope::Package));
}

#[test]
fn an_unknown_text_is_no_scope() {
    assert_eq!(Scope::from_text("module"), None);
}

#[test]
fn scopes_sort_diff_method_change_class_class_change_file_package() {
    let mut scopes = vec![
        Scope::Package,
        Scope::File,
        Scope::ClassChange,
        Scope::Change,
        Scope::Class,
        Scope::Diff,
        Scope::Method,
    ];
    scopes.sort();
    assert_eq!(scopes, ALL);
}
