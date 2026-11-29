use super::Value;
use crate::core::domain::key_path::KeyPath;

fn map(pairs: &[(&str, Value)]) -> Value {
    Value::Map(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect(),
    )
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn n(text: &str) -> Value {
    Value::Number(text.to_owned())
}

fn texts(leaves: &[(KeyPath, Value)]) -> Vec<String> {
    leaves.iter().map(|(k, _)| k.to_string()).collect()
}

#[test]
fn maps_flatten_to_dotted_paths() {
    let tree = map(&[(
        "settings",
        map(&[("lines", map(&[("min", n("3")), ("max", n("120"))]))]),
    )]);
    let leaves = tree.flatten();
    assert_eq!(texts(&leaves), ["settings.lines.min", "settings.lines.max"]);
    assert_eq!(leaves[1].1, n("120"));
}

#[test]
fn a_top_level_rules_list_is_indexed_like_any_list_of_maps() {
    let tree = map(&[(
        "rules",
        Value::List(vec![map(&[("id", s("N01")), ("name", s("a"))])]),
    )]);
    let leaves = tree.flatten();
    assert_eq!(texts(&leaves), ["rules[0].id", "rules[0].name"]);
}

#[test]
fn a_list_of_maps_is_indexed_and_a_scalar_list_is_one_leaf() {
    let set = map(&[
        ("languages", Value::List(vec![s("java"), s("typescript")])),
        ("paths", Value::Null),
    ]);
    let tree = map(&[("language_sets", Value::List(vec![set]))]);
    let leaves = tree.flatten();
    assert_eq!(
        texts(&leaves),
        ["language_sets[0].languages", "language_sets[0].paths"]
    );
    assert_eq!(leaves[0].1, Value::List(vec![s("java"), s("typescript")]));
}

#[test]
fn an_empty_list_is_one_leaf() {
    let tree = map(&[("settings", map(&[("exclude_paths", Value::List(vec![]))]))]);
    let leaves = tree.flatten();
    assert_eq!(texts(&leaves), ["settings.exclude_paths"]);
}

#[test]
fn flatten_at_places_leaves_under_a_prefix() {
    let value = map(&[("min", n("1")), ("max", n("80"))]);
    let prefix = KeyPath::root().key("settings").key("lines");
    let leaves = value.flatten_at(&prefix);
    assert_eq!(texts(&leaves), ["settings.lines.min", "settings.lines.max"]);
}

#[test]
fn unflatten_rebuilds_the_tree() {
    let set = map(&[
        ("languages", Value::List(vec![s("java")])),
        ("paths", Value::Null),
    ]);
    let tree = map(&[
        ("settings", map(&[("model", s("fake-model:1b"))])),
        (
            "rules",
            map(&[(
                "N01",
                map(&[("name", s("a")), ("language_sets", Value::List(vec![set]))]),
            )]),
        ),
    ]);
    assert_eq!(Value::unflatten(&tree.flatten()), tree);
}

#[test]
fn child_finds_a_map_key() {
    let tree = map(&[("id", s("P01"))]);
    assert_eq!(tree.child("id"), Some(&s("P01")));
    assert_eq!(tree.child("name"), None);
    assert_eq!(s("x").child("id"), None);
}
