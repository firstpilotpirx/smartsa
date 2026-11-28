use super::Loaded;
use crate::core::application::entry::Entry;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::secret::Secret;
use crate::core::domain::test_fixtures::config;
use crate::core::domain::value::Value;

fn loaded() -> Loaded {
    Loaded {
        config: config(),
        entries: vec![
            Entry {
                key: KeyPath::parse("settings.parallel").unwrap(),
                value: Value::Number("4".into()),
                origin: Origin::File("smartsa.yaml".into()),
            },
            Entry {
                key: KeyPath::parse("settings.base").unwrap(),
                value: Value::Str("develop".into()),
                origin: Origin::Env("SMARTSA_BASE".into()),
            },
        ],
        api_key: Some(Secret::new("fake-key-123".into())),
        api_key_var: "SMARTSA_LLM_API_KEY".into(),
    }
}

#[test]
fn origin_of_names_the_layer_that_won() {
    let view = loaded();
    let base = KeyPath::parse("settings.base").unwrap();
    assert_eq!(
        view.origin_of(&base),
        Some(&Origin::Env("SMARTSA_BASE".into()))
    );
    assert_eq!(
        view.origin_of(&KeyPath::parse("settings.cache").unwrap()),
        None
    );
}

#[test]
fn print_starts_with_the_mode_and_shows_the_key_as_set() {
    let text = loaded().print("branch against develop", "env SMARTSA_BASE");
    let first = text.lines().next().unwrap_or_default();
    assert!(first.starts_with("mode: branch against develop"), "{text}");
    assert!(first.ends_with("# from env SMARTSA_BASE"), "{text}");
    assert!(text.contains("llm_api_key: set"), "{text}");
    assert!(!text.contains("fake-key-123"), "{text}");
}

#[test]
fn debug_never_shows_the_key() {
    assert!(!format!("{:?}", loaded()).contains("fake-key-123"));
}
