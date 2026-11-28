use crate::adapters::secondary::defaults::built_in::defaults_layer::DefaultsLayer;
use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::entries_at;
use crate::core::application::config_layer::ConfigLayer;
use crate::core::application::entry::Entry;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

const PREFIX: &str = "SMARTSA_";
const LEVEL: &str = "__";
const CONFIG_VAR: &str = "SMARTSA_CONFIG";
const DEFAULT_KEY_VAR: &str = "SMARTSA_LLM_API_KEY";
const COLOR_VAR: &str = "SMARTSA_COLOR";
const NO_COLOR_VAR: &str = "NO_COLOR";
const RULES: &str = "RULES";
/// `llm_api_key_env` has no variable of its own (cli-io board).
const KEY_VAR_SETTING: &str = "llm_api_key_env";
const KEY_VAR_SET: &str = "settings.llm_api_key_env=";

/// The `SMARTSA_<KEY>` variables of the environment snapshot in the request;
/// `__` goes one level down, `RULES__<ID>__<FIELD>` reaches a rule by its id,
/// a set `NO_COLOR` turns colour off.
#[derive(Debug, Default)]
pub struct EnvLayer;

impl EnvLayer {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ConfigLayer for EnvLayer {
    fn entries(&self, request: &LoadRequest, below: &[Entry]) -> Result<Vec<Entry>, ConfigError> {
        let skipped = [CONFIG_VAR, DEFAULT_KEY_VAR];
        let key_var = key_var(request, below);
        let mut entries = Vec::new();
        for (var, text) in &request.env {
            let Some(suffix) = var.strip_prefix(PREFIX) else {
                continue;
            };
            if skipped.contains(&var.as_str()) || key_var.as_deref() == Some(var.as_str()) {
                continue;
            }
            let origin = Origin::Env(var.clone());
            let key = key_path(suffix).ok_or_else(|| ConfigError::UnknownKey {
                key: suffix.to_owned(),
                origin: origin.clone(),
            })?;
            entries.extend(entries_at(&key, text, &origin)?);
        }
        let no_color = request.env.get(NO_COLOR_VAR).is_some_and(|v| !v.is_empty());
        if no_color && !request.env.contains_key(COLOR_VAR) {
            entries.push(Entry {
                key: KeyPath::root().key("settings").key("color"),
                value: Value::Str("never".to_owned()),
                origin: Origin::Env(NO_COLOR_VAR.to_owned()),
            });
        }
        Ok(entries)
    }
}

/// The key path a variable suffix names; `None` for an unknown key.
fn key_path(suffix: &str) -> Option<KeyPath> {
    let parts: Vec<&str> = suffix.split(LEVEL).collect();
    if parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    if let [RULES, id, fields @ ..] = parts.as_slice() {
        if fields.is_empty() {
            return None;
        }
        let rule = KeyPath::root().key("rules").key(id);
        return Some(
            fields
                .iter()
                .fold(rule, |path, f| path.key(&f.to_lowercase())),
        );
    }
    let top = parts.first()?.to_lowercase();
    if top == KEY_VAR_SETTING || !DefaultsLayer::settings_keys().contains(&top.as_str()) {
        return None;
    }
    let settings = KeyPath::root().key("settings");
    Some(
        parts
            .iter()
            .fold(settings, |path, p| path.key(&p.to_lowercase())),
    )
}

/// The variable the file or a `--set` names in `llm_api_key_env`: it holds
/// the key, not a setting.
fn key_var(request: &LoadRequest, below: &[Entry]) -> Option<String> {
    let from_set = request
        .sets
        .iter()
        .rev()
        .find_map(|set| set.strip_prefix(KEY_VAR_SET).map(str::to_owned));
    let named = KeyPath::root().key("settings").key(KEY_VAR_SETTING);
    from_set.or_else(|| {
        below.iter().rev().find_map(|entry| match &entry.value {
            Value::Str(var) if entry.key == named => Some(var.clone()),
            _ => None,
        })
    })
}
