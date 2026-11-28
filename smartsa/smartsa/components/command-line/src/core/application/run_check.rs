use std::sync::Arc;

use super::check_run::CheckRun;
use super::run_command::RunCommand;
use super::run_outcome::RunOutcome;
use super::settings_source::SettingsSource;
use super::settings_view::SettingsView;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::mode::Mode;

/// Runs one check: reads the settings, prints the merged view on request.
pub struct RunCheck {
    settings: Arc<dyn SettingsSource>,
}

impl RunCheck {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsSource>) -> Self {
        Self { settings }
    }
}

impl CheckRun for RunCheck {
    fn run(&self, command: &RunCommand) -> RunOutcome {
        match self.settings.load(command) {
            Ok(view) => RunOutcome {
                exit: ExitCode::Passed,
                stdout: if command.print_config {
                    print_view(command, view.as_ref())
                } else {
                    String::new()
                },
                failure: None,
            },
            Err(failure) => RunOutcome {
                exit: ExitCode::Failed,
                stdout: String::new(),
                failure: Some(failure),
            },
        }
    }
}

/// The merged view with the mode line: the chosen mode from its option,
/// else the branch against `settings.base` from the layer of that value.
fn print_view(command: &RunCommand, view: &dyn SettingsView) -> String {
    let (line, origin) = if let Some(chosen) = &command.mode {
        (chosen.mode.text(), format!("flag {}", chosen.flag))
    } else {
        let (base, origin) = view.base();
        (Mode::Base { base }.text(), origin)
    };
    view.print(&line, &origin)
}

#[cfg(test)]
#[path = "run_check_test.rs"]
mod run_check_test;
