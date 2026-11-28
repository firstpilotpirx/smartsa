use super::Value;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;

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

fn file() -> Origin {
    Origin::File("smartsa.yaml".into())
}

fn texts(leaves: &[(KeyPath, Value)]) -> Vec<String> {
    leaves.iter().map(|(k, _)| k.to_string()).collect()
}

fn rule(id: &str, name: &str) -> Value {
    map(&[("id", s(id)), ("name", s(name))])
}

#[test]
fn maps_flatten_to_dotted_paths() {
    let tree = map(&[(
        "settings",
        map(&[("lines", map(&[("min", n("3")), ("max", n("120"))]))]),
    )]);
    let leaves = tree.flatten(&file()).unwrap();
    assert_eq!(texts(&leaves), ["settings.lines.min", "settings.lines.max"]);
    assert_eq!(leaves[1].1, n("120"));
}

#[test]
fn rules_are_keyed_by_id_in_file_order() {
    let tree = map(&[(
        "rules",
        Value::List(vec![rule("N01", "a"), rule("D01", "b")]),
    )]);
    let leaves = tree.flatten(&file()).unwrap();
    assert_eq!(texts(&leaves), ["rules.N01.name", "rules.D01.name"]);
}

#[test]
fn a_duplicate_rule_id_fails_with_its_layer() {
    let tree = map(&[(
        "rules",
        Value::List(vec![rule("N01", "a"), rule("N01", "b")]),
    )]);
    let error = tree.flatten(&file()).unwrap_err();
    assert_eq!(
        error,
        ConfigError::DuplicateRuleId {
            id: "N01".into(),
            origin: file()
        }
    );
}

#[test]
fn a_list_of_maps_is_indexed_and_a_scalar_list_is_one_leaf() {
    let set = map(&[
        ("languages", Value::List(vec![s("java"), s("typescript")])),
        ("paths", Value::Null),
    ]);
    let tree = map(&[(
        "rules",
        Value::List(vec![map(&[
            ("id", s("N01")),
            ("language_sets", Value::List(vec![set])),
        ])]),
    )]);
    let leaves = tree.flatten(&file()).unwrap();
    assert_eq!(
        texts(&leaves),
        [
            "rules.N01.language_sets[0].languages",
            "rules.N01.language_sets[0].paths"
        ]
    );
    assert_eq!(leaves[0].1, Value::List(vec![s("java"), s("typescript")]));
}

#[test]
fn an_empty_list_is_one_leaf() {
    let tree = map(&[("settings", map(&[("exclude_paths", Value::List(vec![]))]))]);
    let leaves = tree.flatten(&file()).unwrap();
    assert_eq!(texts(&leaves), ["settings.exclude_paths"]);
}

#[test]
fn flatten_at_places_leaves_under_a_prefix() {
    let value = map(&[("min", n("1")), ("max", n("80"))]);
    let prefix = KeyPath::root().key("settings").key("lines");
    let leaves = value.flatten_at(&prefix, &file()).unwrap();
    assert_eq!(texts(&leaves), ["settings.lines.min", "settings.lines.max"]);
}

#[test]
fn unflatten_rebuilds_the_tree_with_rule_ids_first() {
    let set = map(&[
        ("languages", Value::List(vec![s("java")])),
        ("paths", Value::Null),
    ]);
    let tree = map(&[
        ("settings", map(&[("model", s("fake-model:1b"))])),
        (
            "rules",
            Value::List(vec![
                map(&[
                    ("id", s("N01")),
                    ("name", s("a")),
                    ("language_sets", Value::List(vec![set])),
                ]),
                rule("D01", "b"),
            ]),
        ),
    ]);
    let leaves = tree.flatten(&file()).unwrap();
    assert_eq!(Value::unflatten(&leaves), tree);
}
