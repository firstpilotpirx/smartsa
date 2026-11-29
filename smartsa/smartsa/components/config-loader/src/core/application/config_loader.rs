use super::config_decoder::ConfigDecoder;
use super::config_layer::ConfigLayer;
use super::decode_error::DecodeError;
use super::entry::Entry;
use super::load_config::LoadConfig;
use super::load_request::LoadRequest;
use super::loaded::Loaded;
use super::rule_file::RuleFile;
use super::rule_files::RuleFiles;
use crate::core::domain::check_failure::CheckFailure;
use crate::core::domain::config::Config;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::rule::Rule;
use crate::core::domain::secret::Secret;
use crate::core::domain::value::Value;

const RULES: &str = "rules";
const ID: &str = "id";

/// Merges the settings layers in order, key by key, decodes and checks the
/// merged tree, then reads every rule file and keeps the rules the settings
/// turn on; every error is mapped back to the layer or rule file at fault.
pub struct ConfigLoader {
    layers: Vec<Box<dyn ConfigLayer>>,
    decoder: Box<dyn ConfigDecoder>,
    rule_files: Vec<Box<dyn RuleFiles>>,
}

/// One available rule with its leaves, each with the rule file's origin.
struct Available {
    rule: Rule,
    entries: Vec<Entry>,
}

impl ConfigLoader {
    /// `layers` lowest first; `rule_files` in the order their rules are
    /// listed.
    #[must_use]
    pub fn new(
        layers: Vec<Box<dyn ConfigLayer>>,
        decoder: Box<dyn ConfigDecoder>,
        rule_files: Vec<Box<dyn RuleFiles>>,
    ) -> Self {
        Self {
            layers,
            decoder,
            rule_files,
        }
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

    /// Every rule of every rule file, decoded and checked, in source order.
    fn available(
        &self,
        request: &LoadRequest,
        config: &Config,
    ) -> Result<Vec<Available>, ConfigError> {
        let mut available = Vec::new();
        for source in &self.rule_files {
            for file in source.files(&request.cwd, &config.settings.rule_paths)? {
                available.push(self.read_rule(&file)?);
            }
        }
        Ok(available)
    }

    fn read_rule(&self, file: &RuleFile) -> Result<Available, ConfigError> {
        let origin = &file.origin;
        let Some(Value::Str(id)) = file.tree.child(ID) else {
            return Err(ConfigError::MissingKey {
                key: ID.to_owned(),
                origin: origin.clone(),
            });
        };
        let key = KeyPath::root().key(RULES).key(id);
        let rule = self
            .decoder
            .decode_rule(&key, &file.tree)
            .map_err(|error| decode_failure(&error, origin.clone()))?;
        rule.check()
            .map_err(|failure| check_failure(&failure, origin.clone()))?;
        let fields = match &file.tree {
            Value::Map(pairs) => pairs.iter().filter(|(name, _)| name != ID).cloned().collect(),
            _ => Vec::new(),
        };
        let entries = Value::Map(fields)
            .flatten_at(&key)
            .into_iter()
            .map(|(key, value)| Entry {
                key,
                value,
                origin: origin.clone(),
            })
            .collect();
        Ok(Available { rule, entries })
    }
}

impl LoadConfig for ConfigLoader {
    fn load(&self, request: &LoadRequest) -> Result<Loaded, ConfigError> {
        let mut entries = self.merge(request)?;
        refuse_rules_outside_settings(&entries)?;
        let leaves: Vec<(KeyPath, Value)> = entries
            .iter()
            .map(|entry| (entry.key.clone(), entry.value.clone()))
            .collect();
        let mut config = self
            .decoder
            .decode(&Value::unflatten(&leaves))
            .map_err(|error| decode_failure(&error, origin_near(error.key(), &entries)))?;
        config
            .check()
            .map_err(|failure| check_failure(&failure, origin_near(failure.key(), &entries)))?;
        let available = self.available(request, &config)?;
        for on in turned_on(available, &config.settings.rules)? {
            config.rules.push(on.rule);
            entries.extend(on.entries);
        }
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

/// Rule bodies live only in rule files: a top-level `rules` key from the
/// settings file is the old form, from any other layer an unknown key.
fn refuse_rules_outside_settings(entries: &[Entry]) -> Result<(), ConfigError> {
    let Some(entry) = entries
        .iter()
        .find(|entry| entry.key.segments().first().is_some_and(|s| s == RULES))
    else {
        return Ok(());
    };
    Err(match &entry.origin {
        Origin::File(_) => ConfigError::OldRulesForm {
            origin: entry.origin.clone(),
        },
        _ => ConfigError::UnknownKey {
            key: entry.key.to_string(),
            origin: entry.origin.clone(),
        },
    })
}

/// The available rules the `settings.rules` ids name, in available order.
///
/// # Errors
///
/// `UnknownRuleId` for an id no available rule has.
fn turned_on(available: Vec<Available>, named: &[String]) -> Result<Vec<Available>, ConfigError> {
    if let Some(unknown) = named
        .iter()
        .find(|id| !available.iter().any(|a| a.rule.id == **id))
    {
        return Err(ConfigError::UnknownRuleId {
            id: unknown.clone(),
            known: available.iter().map(|a| a.rule.id.clone()).collect(),
        });
    }
    Ok(available
        .into_iter()
        .filter(|a| named.contains(&a.rule.id))
        .collect())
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

fn decode_failure(error: &DecodeError, origin: Origin) -> ConfigError {
    let key = error.key().to_string();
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

fn check_failure(failure: &CheckFailure, origin: Origin) -> ConfigError {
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
