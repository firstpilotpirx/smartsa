use super::print_merged;
use crate::core::application::entry::Entry;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

const KEY_VAR: &str = "SMARTSA_LLM_API_KEY";

fn file() -> Origin {
    Origin::File("smartsa.yaml".into())
}

fn entry(key: &str, value: Value, origin: Origin) -> Entry {
    Entry {
        key: KeyPath::parse(key).unwrap(),
        value,
        origin,
    }
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn n(text: &str) -> Value {
    Value::Number(text.to_owned())
}

fn print(entries: &[Entry]) -> String {
    print_merged("branch against main", "default", entries, KEY_VAR, false)
}

fn line_of(text: &str, key: &str) -> String {
    let start = format!("{key}: ");
    text.lines()
        .find(|l| l.starts_with(&start))
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn a_short_line_pads_the_origin_to_column_55() {
    let text = print(&[entry("settings.parallel", n("4"), file())]);
    let line = line_of(&text, "settings.parallel");
    assert_eq!(
        line,
        format!("{:<55}# from smartsa.yaml", "settings.parallel: 4")
    );
}

#[test]
fn a_long_line_keeps_two_spaces_before_the_origin() {
    let regex = "^(get|find|is|has|load|fetch|count)[A-Z]";
    let text = print(&[entry(
        "rules.N01.language_sets[0].name_regex",
        s(regex),
        file(),
    )]);
    assert_eq!(
        line_of(&text, "rules.N01.language_sets[0].name_regex"),
        format!("rules.N01.language_sets[0].name_regex: {regex}  # from smartsa.yaml")
    );
}

#[test]
fn the_mode_comes_first() {
    let text = print(&[entry("settings.parallel", n("4"), file())]);
    assert_eq!(
        text.lines().next().unwrap_or_default(),
        format!("{:<55}# from default", "mode: branch against main")
    );
}

#[test]
fn settings_follow_the_example_order_then_template_then_rules_in_file_order() {
    let entries = [
        entry("rules.N01.name", s("Query"), file()),
        entry("settings.stats_dir", s(".smartsa/stats"), Origin::Default),
        entry("settings.cache", Value::Bool(true), Origin::Default),
        entry("settings.rules", Value::List(vec![]), Origin::Default),
        entry("settings.stats", Value::Bool(true), Origin::Default),
        entry("prompt_template", s("one\ntwo\n"), file()),
        entry("settings.llm_api_key_env", s(KEY_VAR), Origin::Default),
        entry("settings.llm_timeout_seconds", n("60"), Origin::Default),
        entry("rules.D01.name", s("Docs"), file()),
        entry("settings.model", s("fake-model:1b"), file()),
    ];
    let text = print(&entries);
    let keys: Vec<&str> = text
        .lines()
        .map(|l| l.split(": ").next().unwrap_or_default())
        .collect();
    assert_eq!(
        keys,
        [
            "mode",
            "settings.model",
            "settings.llm_api_key_env",
            "llm_api_key",
            "settings.llm_timeout_seconds",
            "settings.cache",
            "settings.stats",
            "settings.stats_dir",
            "settings.rules",
            "prompt_template",
            "rules.N01.name",
            "rules.D01.name",
        ]
    );
}

#[test]
fn the_api_key_line_says_set_or_not_set_with_its_variable() {
    let entries = [entry(
        "settings.llm_api_key_env",
        s(KEY_VAR),
        Origin::Default,
    )];
    let set = print_merged("m", "default", &entries, KEY_VAR, true);
    assert_eq!(
        line_of(&set, "llm_api_key"),
        format!("{:<55}# from env SMARTSA_LLM_API_KEY", "llm_api_key: set")
    );
    let unset = print_merged("m", "default", &entries, KEY_VAR, false);
    assert_eq!(
        line_of(&unset, "llm_api_key"),
        format!(
            "{:<55}# from env SMARTSA_LLM_API_KEY",
            "llm_api_key: not set"
        )
    );
}

#[test]
fn a_multi_line_text_shows_its_line_count() {
    let text = print(&[
        entry("prompt_template", s(&"line\n".repeat(27)), file()),
        entry("rules.N01.prompt.question", s("Does it?\n"), file()),
    ]);
    assert!(line_of(&text, "prompt_template").starts_with("prompt_template: <27 lines> "));
    assert!(
        line_of(&text, "rules.N01.prompt.question")
            .starts_with("rules.N01.prompt.question: Does it? ")
    );
}

#[test]
fn scalars_print_as_yaml_scalars() {
    let text = print(&[
        entry("rules.N01.lines", Value::Null, file()),
        entry("rules.N01.enabled", Value::Bool(false), file()),
        entry("settings.temperature", n("0.2"), file()),
        entry("settings.cache_dir", s(".smartsa/cache"), Origin::Default),
        entry(
            "settings.llm_url",
            s("http://localhost:11434/v1"),
            Origin::Default,
        ),
    ]);
    assert!(line_of(&text, "rules.N01.lines").starts_with("rules.N01.lines: null "));
    assert!(line_of(&text, "rules.N01.enabled").starts_with("rules.N01.enabled: false "));
    assert!(line_of(&text, "settings.temperature").starts_with("settings.temperature: 0.2 "));
    assert!(
        line_of(&text, "settings.cache_dir").starts_with("settings.cache_dir: .smartsa/cache ")
    );
    assert!(
        line_of(&text, "settings.llm_url")
            .starts_with("settings.llm_url: http://localhost:11434/v1 ")
    );
}

#[test]
fn a_string_that_yaml_would_misread_is_double_quoted() {
    let text = print(&[
        entry("rules.N01.name", s("a # b"), file()),
        entry("rules.D01.name", s("key: value"), file()),
        entry(
            "rules.N01.language_sets[0].skip_if_regex",
            s("@Cacheable|@Lazy"),
            file(),
        ),
        entry("settings.base", s(""), file()),
        entry("rules.D01.prompt.question", s("say \"hi\""), file()),
    ]);
    assert!(line_of(&text, "rules.N01.name").starts_with("rules.N01.name: \"a # b\" "));
    assert!(line_of(&text, "rules.D01.name").starts_with("rules.D01.name: \"key: value\" "));
    assert!(
        line_of(&text, "rules.N01.language_sets[0].skip_if_regex")
            .starts_with("rules.N01.language_sets[0].skip_if_regex: \"@Cacheable|@Lazy\" ")
    );
    assert!(line_of(&text, "settings.base").starts_with("settings.base: \"\" "));
    assert!(
        line_of(&text, "rules.D01.prompt.question")
            .starts_with("rules.D01.prompt.question: say \"hi\" ")
    );
}

#[test]
fn a_scalar_list_prints_as_a_flow_list() {
    let text = print(&[
        entry(
            "settings.exclude_paths",
            Value::List(vec![s("**/generated/**"), s("**/build/**")]),
            file(),
        ),
        entry(
            "rules.N01.language_sets[0].languages",
            Value::List(vec![s("java"), s("typescript")]),
            file(),
        ),
        entry(
            "rules.N01.language_sets[0].examples",
            Value::List(vec![]),
            file(),
        ),
    ]);
    assert_eq!(
        line_of(&text, "settings.exclude_paths"),
        "settings.exclude_paths: [\"**/generated/**\", \"**/build/**\"]  # from smartsa.yaml"
    );
    assert!(
        line_of(&text, "rules.N01.language_sets[0].languages")
            .starts_with("rules.N01.language_sets[0].languages: [java, typescript]  ")
    );
    assert!(
        line_of(&text, "rules.N01.language_sets[0].examples")
            .starts_with("rules.N01.language_sets[0].examples: [] ")
    );
}
