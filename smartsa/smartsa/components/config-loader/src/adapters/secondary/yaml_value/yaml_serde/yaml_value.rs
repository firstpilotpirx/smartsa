use crate::core::application::entry::Entry;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// Reads one value written as YAML and places its leaves under `key`, each
/// with `origin`: how the environment and `--set` give a value.
///
/// # Errors
///
/// `Parse` naming the key when the text is not valid YAML.
pub fn entries_at(key: &KeyPath, text: &str, origin: &Origin) -> Result<Vec<Entry>, ConfigError> {
    let value = parse_yaml(text).map_err(|message| ConfigError::Parse {
        origin: origin.clone(),
        message: format!("{key}: {message}"),
    })?;
    Ok(value
        .flatten_at(key, origin)?
        .into_iter()
        .map(|(key, value)| Entry {
            key,
            value,
            origin: origin.clone(),
        })
        .collect())
}

/// Reads YAML text into a settings tree, map keys in order and numbers as
/// their text.
///
/// # Errors
///
/// The parser's message when the text is not valid YAML.
pub fn parse_yaml(text: &str) -> Result<Value, String> {
    let parsed: yaml_serde::Value = yaml_serde::from_str(text).map_err(|e| e.to_string())?;
    Ok(to_value(parsed))
}

fn to_value(yaml: yaml_serde::Value) -> Value {
    match yaml {
        yaml_serde::Value::Null => Value::Null,
        yaml_serde::Value::Bool(flag) => Value::Bool(flag),
        yaml_serde::Value::Number(number) => Value::Number(number.to_string()),
        yaml_serde::Value::String(text) => Value::Str(text),
        yaml_serde::Value::Sequence(items) => {
            Value::List(items.into_iter().map(to_value).collect())
        }
        yaml_serde::Value::Mapping(pairs) => Value::Map(
            pairs
                .into_iter()
                .map(|(key, value)| (key_text(key), to_value(value)))
                .collect(),
        ),
        yaml_serde::Value::Tagged(tagged) => to_value(tagged.value),
    }
}

fn key_text(key: yaml_serde::Value) -> String {
    match key {
        yaml_serde::Value::String(text) => text,
        yaml_serde::Value::Number(number) => number.to_string(),
        yaml_serde::Value::Bool(flag) => flag.to_string(),
        yaml_serde::Value::Null => "null".to_owned(),
        other => format!("{other:?}"),
    }
}
