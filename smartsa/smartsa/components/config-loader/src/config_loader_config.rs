use std::sync::Arc;

use crate::adapters::primary::settings::gateway::settings_gateway::SettingsGateway;
use crate::adapters::secondary::decoder::serde::serde_decoder::SerdeDecoder;
use crate::adapters::secondary::defaults::built_in::defaults_layer::DefaultsLayer;
use crate::adapters::secondary::env::snapshot::env_layer::EnvLayer;
use crate::adapters::secondary::flags::args::flags_layer::FlagsLayer;
use crate::adapters::secondary::rule_files::built_in::built_in_rule_files::BuiltInRuleFiles;
use crate::adapters::secondary::rule_files::fs::fs_rule_files::FsRuleFiles;
use crate::adapters::secondary::yaml_file::yaml_serde::fs_text_source::FsTextSource;
use crate::adapters::secondary::yaml_file::yaml_serde::text_source::TextSource;
use crate::adapters::secondary::yaml_file::yaml_serde::yaml_file_layer::YamlFileLayer;
use crate::core::application::config_loader::ConfigLoader;
use crate::core::application::load_config::LoadConfig;
use crate::core::application::rule_files::RuleFiles;

/// Wires the four layers and the decoder into the loader and its gateway.
pub struct ConfigLoaderConfig;

impl ConfigLoaderConfig {
    /// The loader with the settings file read from `source` and the
    /// built-in rule files.
    #[must_use]
    pub fn loader(source: Box<dyn TextSource>) -> Arc<dyn LoadConfig> {
        Self::loader_with(source, vec![Box::new(BuiltInRuleFiles::new())])
    }

    /// The loader with the settings file read from `source` and the rule
    /// files of `rule_files`, listed in that order.
    #[must_use]
    pub fn loader_with(
        source: Box<dyn TextSource>,
        rule_files: Vec<Box<dyn RuleFiles>>,
    ) -> Arc<dyn LoadConfig> {
        Arc::new(ConfigLoader::new(
            vec![
                Box::new(DefaultsLayer::new()),
                Box::new(YamlFileLayer::new(source)),
                Box::new(EnvLayer::new()),
                Box::new(FlagsLayer::new()),
            ],
            Box::new(SerdeDecoder::new()),
            rule_files,
        ))
    }

    /// The gateway with the settings file read from `source`.
    #[must_use]
    pub fn gateway(source: Box<dyn TextSource>) -> SettingsGateway {
        SettingsGateway::new(Self::loader(source))
    }

    /// The gateway with the settings file read from `source`, the built-in
    /// rule files and the rule files `external` finds under the rule paths.
    #[must_use]
    pub fn gateway_with(
        source: Box<dyn TextSource>,
        external: Box<dyn RuleFiles>,
    ) -> SettingsGateway {
        SettingsGateway::new(Self::loader_with(
            source,
            vec![Box::new(BuiltInRuleFiles::new()), external],
        ))
    }

    /// The gateway that reads the settings file from the disk.
    #[must_use]
    pub fn real_gateway() -> SettingsGateway {
        Self::gateway_with(Box::new(FsTextSource::new()), Box::new(FsRuleFiles::new()))
    }
}

#[cfg(test)]
#[path = "config_loader_config_test.rs"]
mod config_loader_config_test;
