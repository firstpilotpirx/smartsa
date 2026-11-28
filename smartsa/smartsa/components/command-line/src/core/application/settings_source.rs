use super::run_command::RunCommand;
use super::run_failure::RunFailure;
use super::settings_view::SettingsView;

/// Port: the merged and checked settings of a run.
#[cfg_attr(test, mockall::automock)]
pub trait SettingsSource {
    /// The settings of `command`, or why they are broken.
    fn load(&self, command: &RunCommand) -> Result<Box<dyn SettingsView>, RunFailure>;
}
