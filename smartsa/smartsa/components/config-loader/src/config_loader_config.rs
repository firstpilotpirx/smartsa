use std::sync::Arc;

use crate::adapters::primary::settings::gateway::settings_gateway::SettingsGateway;
use crate::adapters::secondary::decoder::serde::serde_decoder::SerdeDecoder;
use crate::adapters::secondary::defaults::built_in::defaults_layer::DefaultsLayer;
use crate::adapters::secondary::env::snapshot::env_layer::EnvLayer;
use crate::adapters::secondary::flags::args::flags_layer::FlagsLayer;
use crate::adapters::secondary::yaml_file::yaml_serde::fs_text_source::FsTextSource;
use crate::adapters::secondary::yaml_file::yaml_serde::text_source::TextSource;
use crate::adapters::secondary::yaml_file::yaml_serde::yaml_file_layer::YamlFileLayer;
use crate::core::application::config_loader::ConfigLoader;
use crate::core::application::load_config::LoadConfig;

/// Wires the four layers and the decoder into the loader and its gateway.
pub struct ConfigLoaderConfig;

impl ConfigLoaderConfig {
    /// The loader with the settings file read from `source`.
    #[must_use]
    pub fn loader(source: Box<dyn TextSource>) -> Arc<dyn LoadConfig> {
        Arc::new(ConfigLoader::new(
            vec![
                Box::new(DefaultsLayer::new()),
                Box::new(YamlFileLayer::new(source)),
                Box::new(EnvLayer::new()),
                Box::new(FlagsLayer::new()),
            ],
            Box::new(SerdeDecoder::new()),
        ))
    }

    /// The gateway with the settings file read from `source`.
    #[must_use]
    pub fn gateway(source: Box<dyn TextSource>) -> SettingsGateway {
        SettingsGateway::new(Self::loader(source))
    }

    /// The gateway that reads the settings file from the disk.
    #[must_use]
    pub fn real_gateway() -> SettingsGateway {
        Self::gateway(Box::new(FsTextSource::new()))
    }
}
