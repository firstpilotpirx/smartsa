use config_loader::MergedSettings;

use crate::core::application::settings_view::SettingsView;

/// The merged settings of Config loader's gateway, as the command line sees them.
pub struct GatewaySettingsView {
    merged: MergedSettings,
}

impl GatewaySettingsView {
    #[must_use]
    pub fn new(merged: MergedSettings) -> Self {
        Self { merged }
    }
}

impl SettingsView for GatewaySettingsView {
    fn base(&self) -> (String, String) {
        self.merged.base()
    }

    fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        self.merged.print(mode_line, mode_origin)
    }
}
