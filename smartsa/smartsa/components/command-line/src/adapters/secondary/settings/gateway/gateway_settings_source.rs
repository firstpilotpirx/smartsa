use config_loader::{SettingsError, SettingsFlag, SettingsGateway, SettingsRequest};

use super::gateway_settings_view::GatewaySettingsView;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::SettingsSource;
use crate::core::application::settings_view::SettingsView;

/// Settings source that calls Config loader's primary settings gateway.
pub struct GatewaySettingsSource {
    gateway: SettingsGateway,
}

impl GatewaySettingsSource {
    #[must_use]
    pub fn new(gateway: SettingsGateway) -> Self {
        Self { gateway }
    }
}

impl SettingsSource for GatewaySettingsSource {
    fn load(&self, command: &RunCommand) -> Result<Box<dyn SettingsView>, RunFailure> {
        self.gateway
            .load(&to_request(command))
            .map(|merged| Box::new(GatewaySettingsView::new(merged)) as Box<dyn SettingsView>)
            .map_err(|error| to_failure(&error))
    }
}

fn to_request(command: &RunCommand) -> SettingsRequest {
    SettingsRequest {
        cwd: command.cwd.clone(),
        config_flag: command.config.clone(),
        env: command.env.clone(),
        flags: command
            .settings
            .iter()
            .map(|setting| SettingsFlag {
                flag: setting.flag.clone(),
                key: setting.key.clone(),
                value: setting.value.clone(),
            })
            .collect(),
        sets: command.sets.clone(),
        only_rules: command.rules.clone(),
        skip_rules: command.skip_rules.clone(),
    }
}

fn to_failure(error: &SettingsError) -> RunFailure {
    RunFailure {
        text: error.text().to_owned(),
        hint: error.hint().to_owned(),
    }
}
