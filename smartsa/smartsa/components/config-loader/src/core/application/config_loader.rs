use super::config_decoder::ConfigDecoder;
use super::config_layer::ConfigLayer;
use super::decode_error::DecodeError;
use super::entry::Entry;
use super::load_config::LoadConfig;
use super::load_request::LoadRequest;
use super::loaded::Loaded;
use crate::core::domain::check_failure::CheckFailure;
use crate::core::domain::config::Config;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::secret::Secret;
use crate::core::domain::value::Value;

/// Merges the layers in order, key by key, decodes the merged tree and checks
/// it; every error is mapped back to the layer of the key at fault.
pub struct ConfigLoader {
    layers: Vec<Box<dyn ConfigLayer>>,
    decoder: Box<dyn ConfigDecoder>,
}

impl ConfigLoader {
    /// `layers` lowest first.
    #[must_use]
    pub fn new(layers: Vec<Box<dyn ConfigLayer>>, decoder: Box<dyn ConfigDecoder>) -> Self {
        Self { layers, decoder }
    }

    fn merge(&self, request: &LoadRequest) -> Result<Vec<Entry>, ConfigError> {
        let mut merged: Vec<Entry> = Vec::new();
        for layer in &self.layers {
            for entry in layer.entries(request, &merged)? {
                match merged.iter_mut().find(|known| known.key == entry.key) {
                    Some(known) => *known = entry,
                    None => merged.push(entry),
                }
            }
        }
        Ok(merged)
    }
}

impl LoadConfig for ConfigLoader {
    fn load(&self, request: &LoadRequest) -> Result<Loaded, ConfigError> {
        let entries = self.merge(request)?;
        let leaves: Vec<(KeyPath, Value)> = entries
            .iter()
            .map(|entry| (entry.key.clone(), entry.value.clone()))
            .collect();
        let config = self
            .decoder
            .decode(&Value::unflatten(&leaves))
            .map_err(|error| decode_failure(&error, &entries))?;
        config
            .check()
            .map_err(|failure| check_failure(&failure, &entries))?;
        check_rule_ids(&config, request)?;
        let api_key_var = config.settings.llm_api_key_env.clone();
        let api_key = request
            .env
            .get(&api_key_var)
            .filter(|value| !value.is_empty())
            .map(|value| Secret::new(value.clone()));
        Ok(Loaded {
            config,
            entries,
            api_key,
            api_key_var,
        })
    }
}

/// The layer of `key`, or of its nearest parent that some layer set.
fn origin_near(key: &KeyPath, entries: &[Entry]) -> Origin {
    let mut path = Some(key.clone());
    while let Some(current) = path {
        if let Some(entry) = entries.iter().find(|entry| entry.key.starts_with(&current)) {
            return entry.origin.clone();
        }
        path = current.parent();
    }
    Origin::Default
}

fn decode_failure(error: &DecodeError, entries: &[Entry]) -> ConfigError {
    let key = error.key().to_string();
    let origin = origin_near(error.key(), entries);
    match error {
        DecodeError::Unknown { .. } => ConfigError::UnknownKey { key, origin },
        DecodeError::Missing { .. } => ConfigError::MissingKey { key, origin },
        DecodeError::BadValue { value, allowed, .. } => ConfigError::BadValue {
            key,
            origin,
            value: value.clone(),
            allowed: allowed.clone(),
        },
        DecodeError::Other { message, .. } => ConfigError::BadRule {
            key,
            origin,
            what: message.clone(),
        },
    }
}

fn check_failure(failure: &CheckFailure, entries: &[Entry]) -> ConfigError {
    let origin = origin_near(failure.key(), entries);
    match failure {
        CheckFailure::LanguageInTwoSets { rule, language, .. } => ConfigError::LanguageInTwoSets {
            rule: rule.clone(),
            language: language.clone(),
            origin,
        },
        CheckFailure::VotesBelowOne { key } | CheckFailure::LinesMinAboveMax { key } => {
            ConfigError::BadRule {
                key: key.to_string(),
                origin,
                what: failure.what(),
            }
        }
    }
}

fn check_rule_ids(config: &Config, request: &LoadRequest) -> Result<(), ConfigError> {
    let known = config.rule_ids();
    match request
        .only_rules
        .iter()
        .chain(&request.skip_rules)
        .find(|id| !known.contains(id))
    {
        Some(id) => Err(ConfigError::UnknownRuleId {
            id: id.clone(),
            known,
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "config_loader_test.rs"]
mod config_loader_test;
