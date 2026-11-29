use crate::core::application::config_layer::ConfigLayer;
use crate::core::application::entry::Entry;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// The built-in default of every settings key but `model`, in the example
/// file's key order, then the built-in prompt template, change prompt
/// template and pair prompt template.
#[derive(Debug, Default)]
pub struct DefaultsLayer;

impl DefaultsLayer {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Whether `path` (dotted, below `settings`) is a settings key or a map
    /// of settings keys: `lines` and `lines.max` are, `rules.N01` is not.
    #[must_use]
    pub fn is_settings_path(path: &str) -> bool {
        path == MODEL
            || DEFAULTS.iter().any(|(key, _)| {
                *key == path
                    || key
                        .strip_prefix(path)
                        .is_some_and(|rest| rest.starts_with('.'))
            })
    }
}

const MODEL: &str = "model";
const PROMPT_TEMPLATE: &str = "prompt_template";
/// The prompt template built into the binary.
const BUILT_IN_TEMPLATE: &str = include_str!("../../../../../rules/prompt_template.txt");
const CHANGE_PROMPT_TEMPLATE: &str = "change_prompt_template";
/// The change prompt template built into the binary.
const BUILT_IN_CHANGE_TEMPLATE: &str =
    include_str!("../../../../../rules/change_prompt_template.txt");
const PAIR_PROMPT_TEMPLATE: &str = "pair_prompt_template";
/// The pair prompt template built into the binary.
const BUILT_IN_PAIR_TEMPLATE: &str = include_str!("../../../../../rules/pair_prompt_template.txt");

impl ConfigLayer for DefaultsLayer {
    fn entries(&self, _request: &LoadRequest, _below: &[Entry]) -> Result<Vec<Entry>, ConfigError> {
        let settings = KeyPath::root().key("settings");
        let mut entries: Vec<Entry> = DEFAULTS
            .iter()
            .map(|(key, value)| Entry {
                key: key
                    .split('.')
                    .fold(settings.clone(), |path, name| path.key(name)),
                value: value.to_value(),
                origin: Origin::Default,
            })
            .collect();
        entries.push(Entry {
            key: KeyPath::root().key(PROMPT_TEMPLATE),
            value: Value::Str(BUILT_IN_TEMPLATE.to_owned()),
            origin: Origin::Default,
        });
        entries.push(Entry {
            key: KeyPath::root().key(CHANGE_PROMPT_TEMPLATE),
            value: Value::Str(BUILT_IN_CHANGE_TEMPLATE.to_owned()),
            origin: Origin::Default,
        });
        entries.push(Entry {
            key: KeyPath::root().key(PAIR_PROMPT_TEMPLATE),
            value: Value::Str(BUILT_IN_PAIR_TEMPLATE.to_owned()),
            origin: Origin::Default,
        });
        Ok(entries)
    }
}

/// A default as a constant: the tree value it stands for.
enum DefaultValue {
    Number(&'static str),
    Text(&'static str),
    Flag(bool),
    EmptyList,
}

impl DefaultValue {
    fn to_value(&self) -> Value {
        match self {
            Self::Number(text) => Value::Number((*text).to_owned()),
            Self::Text(text) => Value::Str((*text).to_owned()),
            Self::Flag(flag) => Value::Bool(*flag),
            Self::EmptyList => Value::List(Vec::new()),
        }
    }
}

/// The defaults of `docs/architecture/cli-io.page.yaml`, in the example order.
const DEFAULTS: [(&str, DefaultValue); 19] = [
    ("temperature", DefaultValue::Number("0")),
    ("exclude_paths", DefaultValue::EmptyList),
    ("lines.min", DefaultValue::Number("3")),
    ("lines.max", DefaultValue::Number("120")),
    ("only_changed_lines", DefaultValue::Flag(false)),
    ("llm_url", DefaultValue::Text("http://localhost:11434/v1")),
    ("llm_api_key_env", DefaultValue::Text("SMARTSA_LLM_API_KEY")),
    ("llm_timeout_seconds", DefaultValue::Number("60")),
    ("llm_retries", DefaultValue::Number("2")),
    ("parallel", DefaultValue::Number("1")),
    ("base", DefaultValue::Text("main")),
    ("fail_on", DefaultValue::Text("error")),
    ("color", DefaultValue::Text("auto")),
    ("cache", DefaultValue::Flag(true)),
    ("cache_dir", DefaultValue::Text(".smartsa/cache")),
    ("stats", DefaultValue::Flag(true)),
    ("stats_dir", DefaultValue::Text(".smartsa/stats")),
    ("rule_paths", DefaultValue::EmptyList),
    ("rules", DefaultValue::EmptyList),
];

#[cfg(test)]
#[path = "defaults_layer_test.rs"]
mod defaults_layer_test;
