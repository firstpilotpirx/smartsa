use crate::core::application::config_layer::ConfigLayer;
use crate::core::application::entry::Entry;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// The built-in default of every settings key but `model`, in the example
/// file's key order.
#[derive(Debug, Default)]
pub struct DefaultsLayer;

impl DefaultsLayer {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The top-level settings keys: `model` and every key with a default.
    #[must_use]
    pub fn settings_keys() -> Vec<&'static str> {
        let mut keys = vec![MODEL];
        for (key, _) in &DEFAULTS {
            let top = key.split('.').next().unwrap_or(key);
            if !keys.contains(&top) {
                keys.push(top);
            }
        }
        keys
    }
}

const MODEL: &str = "model";

impl ConfigLayer for DefaultsLayer {
    fn entries(&self, _request: &LoadRequest, _below: &[Entry]) -> Result<Vec<Entry>, ConfigError> {
        let settings = KeyPath::root().key("settings");
        Ok(DEFAULTS
            .iter()
            .map(|(key, value)| Entry {
                key: key
                    .split('.')
                    .fold(settings.clone(), |path, name| path.key(name)),
                value: value.to_value(),
                origin: Origin::Default,
            })
            .collect())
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
const DEFAULTS: [(&str, DefaultValue); 15] = [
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
];
