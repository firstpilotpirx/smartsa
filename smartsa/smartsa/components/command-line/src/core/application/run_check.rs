use std::sync::Arc;

use super::check_run::CheckRun;
use super::dry_run_ports::DryRunPorts;
use super::rule_choice::RuleChoice;
use super::run_command::RunCommand;
use super::run_failure::RunFailure;
use super::run_outcome::RunOutcome;
use super::settings_source::SettingsSource;
use super::settings_view::SettingsView;
use crate::core::domain::dry_run_listing::DryRunListing;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::mode::Mode;

/// Runs one check: reads the settings, prints the merged view on request,
/// lists the piece and rule pairs on a dry run.
pub struct RunCheck {
    settings: Arc<dyn SettingsSource>,
    ports: DryRunPorts,
}

impl RunCheck {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsSource>, ports: DryRunPorts) -> Self {
        Self { settings, ports }
    }
}

impl CheckRun for RunCheck {
    fn run(&self, command: &RunCommand) -> RunOutcome {
        let view = match self.settings.load(command) {
            Ok(view) => view,
            Err(failure) => return failed(failure),
        };
        let listing = if command.dry_run {
            match self.dry_run(command, view.as_ref()) {
                Ok(listing) => Some(listing),
                Err(failure) => return failed(failure),
            }
        } else {
            None
        };
        RunOutcome {
            exit: ExitCode::Passed,
            stdout: if command.print_config {
                print_view(command, view.as_ref())
            } else {
                String::new()
            },
            listing,
            failure: None,
        }
    }
}

impl RunCheck {
    /// Settings → mode → changed code → pieces → pairs → listing.
    fn dry_run(
        &self,
        command: &RunCommand,
        view: &dyn SettingsView,
    ) -> Result<DryRunListing, RunFailure> {
        let mode = command.mode.as_ref().map_or_else(
            || Mode::Base {
                base: view.base().0,
            },
            |chosen| chosen.mode.clone(),
        );
        let files =
            self.ports
                .changed
                .read(&command.cwd, &mode, &command.stdin, &view.exclude_paths())?;
        let pieces = self.ports.cutting.cut(&files);
        let choice = RuleChoice {
            rules: view.rules(),
            lines: view.lines(),
            only_rules: command.rules.clone(),
            skip_rules: command.skip_rules.clone(),
        };
        let pairs = self.ports.selection.select(&choice, &pieces)?;
        Ok(DryRunListing::new(mode.text(), &pieces, &pairs))
    }
}

fn failed(failure: RunFailure) -> RunOutcome {
    RunOutcome {
        exit: ExitCode::Failed,
        stdout: String::new(),
        listing: None,
        failure: Some(failure),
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
