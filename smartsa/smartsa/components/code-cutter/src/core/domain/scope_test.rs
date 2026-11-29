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
fn each_scope_has_its_settings_name() {
    let names: Vec<&str> = ALL.into_iter().map(Scope::as_str).collect();
    assert_eq!(
        names,
        [
            "diff",
            "method",
            "change",
            "class",
            "class_change",
            "file",
            "package"
        ]
    );
}

#[test]
fn scopes_order_diff_method_change_class_class_change_file_package() {
    let mut scopes = ALL.to_vec();
    scopes.reverse();
    scopes.sort();
    assert_eq!(scopes, ALL);
}
