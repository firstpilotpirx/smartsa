use super::text_source::TextSource;
use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use crate::core::application::config_layer::ConfigLayer;
use crate::core::application::entry::Entry;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// The variable that names another settings file.
const CONFIG_VAR: &str = "SMARTSA_CONFIG";
/// The settings file when nothing names another.
const DEFAULT_FILE: &str = "smartsa.yaml";
/// Keys that would hold an API key, refused anywhere in the file.
const KEY_NAMES: [&str; 2] = ["llm_api_key", "api_key"];
/// Where the key belongs when the file names no variable.
const DEFAULT_KEY_VAR: &str = "SMARTSA_LLM_API_KEY";

/// The project's settings file: `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`.
///
/// Refuses an API key anywhere in the file and two rules with one id.
pub struct YamlFileLayer {
    source: Box<dyn TextSource>,
}

impl YamlFileLayer {
    #[must_use]
    pub fn new(source: Box<dyn TextSource>) -> Self {
        Self { source }
    }
}

impl ConfigLayer for YamlFileLayer {
    fn entries(&self, request: &LoadRequest, _below: &[Entry]) -> Result<Vec<Entry>, ConfigError> {
        let named = request
            .config_flag
            .as_deref()
            .or_else(|| request.env.get(CONFIG_VAR).map(String::as_str));
        let path = named.unwrap_or(DEFAULT_FILE);
        let origin = Origin::File(path.to_owned());
        let parse_error = |message: String| ConfigError::Parse {
            origin: origin.clone(),
            message,
        };
        let text = self
            .source
            .read(&request.cwd.join(path))
            .map_err(parse_error)?
            .ok_or_else(|| ConfigError::NotFound {
                path: named.map_or_else(|| format!("./{DEFAULT_FILE}"), str::to_owned),
            })?;
        let tree = parse_yaml(&text).map_err(parse_error)?;
        let leaves = tree.flatten(&origin)?;
        if let Some((key, _)) = leaves.iter().find(|(key, _)| holds_api_key(key)) {
            return Err(ConfigError::ApiKeyInFile {
                key: key.to_string(),
                origin,
                var: key_var(&leaves),
            });
        }
        Ok(leaves
            .into_iter()
            .map(|(key, value)| Entry {
                key,
                value,
                origin: origin.clone(),
            })
            .collect())
    }
}

fn holds_api_key(key: &KeyPath) -> bool {
    key.segments()
        .iter()
        .any(|segment| KEY_NAMES.contains(&segment.as_str()))
}

fn key_var(leaves: &[(KeyPath, Value)]) -> String {
    let named = KeyPath::root().key("settings").key("llm_api_key_env");
    leaves
        .iter()
        .find_map(|(key, value)| match value {
            Value::Str(var) if *key == named => Some(var.clone()),
            _ => None,
        })
        .unwrap_or_else(|| DEFAULT_KEY_VAR.to_owned())
}
