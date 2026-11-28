use super::Scope;

#[test]
fn each_scope_has_its_settings_name() {
    let names: Vec<&str> = [Scope::Diff, Scope::Method, Scope::Class, Scope::File]
        .into_iter()
        .map(Scope::as_str)
        .collect();
    assert_eq!(names, ["diff", "method", "class", "file"]);
}

#[test]
fn scopes_order_diff_method_class_file() {
    let mut scopes = vec![Scope::File, Scope::Class, Scope::Diff, Scope::Method];
    scopes.sort();
    assert_eq!(
        scopes,
        [Scope::Diff, Scope::Method, Scope::Class, Scope::File]
    );
}
