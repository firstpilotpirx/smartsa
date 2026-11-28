use std::sync::Arc;

use super::merged_settings::MergedSettings;
use super::settings_error::SettingsError;
use super::settings_request::SettingsRequest;
use crate::core::application::flag_entry::FlagEntry;
use crate::core::application::load_config::LoadConfig;
use crate::core::application::load_request::LoadRequest;

/// The in-process entry point other components call for the merged settings.
#[derive(Clone)]
pub struct SettingsGateway {
    loader: Arc<dyn LoadConfig>,
}

impl SettingsGateway {
    #[must_use]
    pub fn new(loader: Arc<dyn LoadConfig>) -> Self {
        Self { loader }
    }

    /// # Errors
    ///
    /// A `SettingsError` with the error and hint texts.
    pub fn load(&self, request: &SettingsRequest) -> Result<MergedSettings, SettingsError> {
        self.loader
            .load(&to_load_request(request))
            .map(MergedSettings::new)
            .map_err(SettingsError::from)
    }
}

fn to_load_request(request: &SettingsRequest) -> LoadRequest {
    LoadRequest {
        cwd: request.cwd.clone(),
        config_flag: request.config_flag.clone(),
        env: request.env.clone(),
        flags: request
            .flags
            .iter()
            .map(|flag| FlagEntry {
                flag: flag.flag.clone(),
                key: flag.key.clone(),
                value: flag.value.clone(),
            })
            .collect(),
        sets: request.sets.clone(),
        only_rules: request.only_rules.clone(),
        skip_rules: request.skip_rules.clone(),
    }
}
