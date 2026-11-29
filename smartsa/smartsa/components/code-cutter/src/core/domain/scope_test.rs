use super::Scope;

#[test]
fn each_scope_has_its_settings_name() {
    let names: Vec<&str> = [
        Scope::Diff,
        Scope::Method,
        Scope::Change,
        Scope::Class,
        Scope::File,
    ]
    .into_iter()
    .map(Scope::as_str)
    .collect();
    assert_eq!(names, ["diff", "method", "change", "class", "file"]);
}

#[test]
fn scopes_order_diff_method_change_class_file() {
    let mut scopes = vec![
        Scope::File,
        Scope::Change,
        Scope::Class,
        Scope::Diff,
        Scope::Method,
    ];
    scopes.sort();
    assert_eq!(
        scopes,
        [
            Scope::Diff,
            Scope::Method,
            Scope::Change,
            Scope::Class,
            Scope::File
        ]
    );
}
