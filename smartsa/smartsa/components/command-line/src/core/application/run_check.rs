use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::SystemTime;

use super::check_items::{check_items, skip_notes};
use super::check_run::CheckRun;
use super::package_pieces::{PackageSources, package_pieces};
use super::pair_checking::{CheckInput, CheckOutput};
use super::pair_up::{PairSources, pair_up};
use super::reporting::ReportInput;
use super::rule_choice::RuleChoice;
use super::run_command::RunCommand;
use super::run_failure::RunFailure;
use super::run_outcome::RunOutcome;
use super::run_ports::RunPorts;
use super::settings_source::SettingsSource;
use super::settings_view::SettingsView;
use crate::core::domain::call_line::CallLine;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::dry_run_listing::DryRunListing;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::stats_records::{RunFacts, stats_records, with_no_pair};
use crate::core::domain::utc_time::UtcTime;

/// Runs one check: reads the settings, prints the merged view on request,
/// lists the piece and rule pairs on a dry run, else asks the model about
/// every pair and writes the report.
pub struct RunCheck {
    settings: Arc<dyn SettingsSource>,
    ports: RunPorts,
}

/// The code a run looks at: the mode, the changed files, the pieces cut from
/// them and from their folders, the rules and the pairs of a piece and a
/// rule.
struct Selected {
    mode: Mode,
    files: Vec<ChangedFile>,
    pieces: Vec<Piece>,
    rules: Vec<RuleFilter>,
    pairs: Vec<Pair>,
}

impl RunCheck {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsSource>, ports: RunPorts) -> Self {
        Self { settings, ports }
    }
}

impl CheckRun for RunCheck {
    fn run(&self, command: &RunCommand) -> RunOutcome {
        let view = match self.settings.load(command) {
            Ok(view) => view,
            Err(failure) => return failed(failure),
        };
        if !command.dry_run && !command.print_config {
            return self
                .check(command, view.as_ref())
                .map_or_else(failed, |outcome| with_no_rule_note(outcome, view.as_ref()));
        }
        let listing = if command.dry_run {
            match self.select(command, view.as_ref()) {
                Ok(selected) => Some(DryRunListing::new(
                    selected.mode.text(),
                    &selected.pieces,
                    &selected.pairs,
                )),
                Err(failure) => return failed(failure),
            }
        } else {
            None
        };
        let outcome = RunOutcome {
            stdout: if command.print_config {
                print_view(command, view.as_ref())
            } else {
                String::new()
            },
            listing,
            ..RunOutcome::default()
        };
        if command.dry_run {
            with_no_rule_note(outcome, view.as_ref())
        } else {
            outcome
        }
    }
}

/// The note of a check run or a dry run that no rule is on for.
const NO_RULE_NOTE: &str =
    "no rule is on; turn rules on with settings.rules, e.g. rules: [N01] or rules: [N]";

/// `outcome` with the no-rule note when the settings turn on no rule.
fn with_no_rule_note(mut outcome: RunOutcome, view: &dyn SettingsView) -> RunOutcome {
    if view.rules().is_empty() {
        outcome.notes.push(NO_RULE_NOTE.to_owned());
    }
    outcome
}

impl RunCheck {
    /// Settings → mode → changed code → pieces → package pieces → pairs →
    /// the pair pieces of two-file rules.
    fn select(
        &self,
        command: &RunCommand,
        view: &dyn SettingsView,
    ) -> Result<Selected, RunFailure> {
        let mode = command.mode.as_ref().map_or_else(
            || Mode::Base {
                base: view.base().0,
            },
            |chosen| chosen.mode.clone(),
        );
        let exclude_paths = view.exclude_paths();
        let changed =
            self.ports
                .changed
                .read(&command.cwd, &mode, &command.stdin, &exclude_paths)?;
        let files = changed.files;
        let deleted = changed.deleted;
        let mut pieces = self.ports.cutting.cut(&files);
        let package = PackageSources {
            cwd: &command.cwd,
            mode: &mode,
            files: &files,
            deleted: &deleted,
            exclude_paths: &exclude_paths,
        };
        pieces.extend(package_pieces(
            &package,
            self.ports.cutting.as_ref(),
            self.ports.working_tree.as_ref(),
        ));
        let rules = view.rules();
        let choice = RuleChoice {
            rules: rules.clone(),
            lines: view.lines(),
        };
        let selected = self.ports.selection.select(&choice, &pieces)?;
        let sources = PairSources {
            cwd: &command.cwd,
            mode: &mode,
            files: &files,
            pieces: &pieces,
            rules: &rules,
        };
        let pairs = pair_up(
            selected,
            &sources,
            self.ports.cutting.as_ref(),
            self.ports.working_tree.as_ref(),
        );
        Ok(Selected {
            mode,
            files,
            pieces,
            rules,
            pairs,
        })
    }

    /// The pairs → the checks → the report → the exit code.
    fn check(
        &self,
        command: &RunCommand,
        view: &dyn SettingsView,
    ) -> Result<RunOutcome, RunFailure> {
        let started = SystemTime::now();
        let selected = self.select(command, view)?;
        let config = view.check_config();
        let items = check_items(&selected.pieces, &selected.pairs, &selected.rules);
        let output = if items.is_empty() {
            CheckOutput::default()
        } else {
            let total = count(items.len());
            let input = CheckInput {
                cwd: command.cwd.clone(),
                config: config.clone(),
                api_key: command
                    .env
                    .get(&config.api_key_env)
                    .filter(|key| !key.is_empty())
                    .cloned(),
                items,
            };
            let mut progress = self.ports.reporting.progress(command.stderr_is_terminal);
            progress.start(total);
            let checked = self
                .ports
                .checking
                .check(&input, &mut |rule, path| progress.step(rule, path));
            progress.finish();
            checked?
        };
        let rules: BTreeSet<&str> = selected.pairs.iter().map(|p| p.rule_id.as_str()).collect();
        let calls_made = output.calls_made.clone();
        let report = ReportInput {
            mode: selected.mode.text(),
            files: count(selected.files.len()),
            pieces: count(selected.pieces.len()),
            rules: count(rules.len()),
            model: config.model.clone(),
            findings: output.findings,
            calls: output.calls,
            cache_hits: output.cache_hits,
            unchecked: output.unchecked,
            duration: output.duration,
            fail_on: config.fail_on.clone(),
            color: config.color.clone(),
            env: command.env.clone(),
            stdout_is_terminal: command.stdout_is_terminal,
            quiet: command.quiet,
            verbose: command.verbose,
            calls_made: output.calls_made,
        };
        let written = self.ports.reporting.write(&report)?;
        let notes = if command.verbose {
            skip_notes(&selected.pieces, &selected.pairs)
        } else {
            Vec::new()
        };
        let mut warnings = output.warnings;
        if config.stats {
            let run = StatsRun {
                command,
                view,
                config: &config,
                started,
                calls: &calls_made,
            };
            if let Err(warning) = self.keep_stats(&run, &selected) {
                warnings.push(warning);
            }
        }
        Ok(RunOutcome {
            notes,
            exit: if written.fails {
                ExitCode::Findings
            } else {
                ExitCode::Passed
            },
            report: written.text,
            warnings,
            ..RunOutcome::default()
        })
    }

    /// Appends one stats record per fitting piece and rule to the month's
    /// stats file; the warning text when the file cannot be written.
    fn keep_stats(&self, run: &StatsRun<'_>, selected: &Selected) -> Result<(), String> {
        let time = UtcTime::from_system_time(run.started);
        let path = run
            .command
            .cwd
            .join(&run.config.stats_dir)
            .join(time.month_file());
        let cannot = |reason: &str| {
            format!(
                "cannot write stats file {}: {reason}",
                path.to_string_lossy()
            )
        };
        let choice = RuleChoice {
            rules: selected.rules.clone(),
            lines: run.view.lines(),
        };
        let decisions = self
            .ports
            .selection
            .explain(&choice, &selected.pieces)
            .map_err(|failure| cannot(&failure.text))?;
        let facts = RunFacts {
            time: time.rfc3339(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            commit: self
                .ports
                .changed
                .top_commit(&run.command.cwd, &selected.mode),
            mode: selected.mode.text(),
            model: run.config.model.clone(),
        };
        let decisions = with_no_pair(decisions, &selected.pairs);
        let records = stats_records(&facts, &selected.pieces, &decisions, run.calls);
        self.ports
            .stats
            .append(&path, &records)
            .map_err(|reason| cannot(&reason))
    }
}

/// What the stats of a check run read besides the selection.
struct StatsRun<'a> {
    command: &'a RunCommand,
    view: &'a dyn SettingsView,
    config: &'a CheckConfig,
    started: SystemTime,
    calls: &'a [CallLine],
}

fn count(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

fn failed(failure: RunFailure) -> RunOutcome {
    RunOutcome {
        exit: ExitCode::Failed,
        failure: Some(failure),
        ..RunOutcome::default()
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
