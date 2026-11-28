use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::entries_at;
use crate::core::application::config_layer::ConfigLayer;
use crate::core::application::entry::Entry;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;

const SET_FLAG: &str = "--set";

/// The named flags of the request in order, then each `--set <path>=<value>`
/// in order; every value is read as YAML.
#[derive(Debug, Default)]
pub struct FlagsLayer;

impl FlagsLayer {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ConfigLayer for FlagsLayer {
    fn entries(&self, request: &LoadRequest, _below: &[Entry]) -> Result<Vec<Entry>, ConfigError> {
        let mut entries = Vec::new();
        for flag in &request.flags {
            let origin = Origin::Flag(flag.flag.clone());
            entries.extend(entries_at(
                &key_path(&flag.key, &origin)?,
                &flag.value,
                &origin,
            )?);
        }
        let origin = Origin::Flag(SET_FLAG.to_owned());
        for set in &request.sets {
            let (key, value) = set.split_once('=').ok_or_else(|| ConfigError::Parse {
                origin: origin.clone(),
                message: format!("{set}: write it as <key>=<value>"),
            })?;
            entries.extend(entries_at(&key_path(key, &origin)?, value, &origin)?);
        }
        Ok(entries)
    }
}

fn key_path(text: &str, origin: &Origin) -> Result<KeyPath, ConfigError> {
    KeyPath::parse(text).ok_or_else(|| ConfigError::UnknownKey {
        key: text.to_owned(),
        origin: origin.clone(),
    })
}
