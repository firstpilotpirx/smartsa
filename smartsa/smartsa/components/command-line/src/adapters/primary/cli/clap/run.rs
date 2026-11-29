use std::ffi::OsString;
use std::io::{Read as _, Write as _};

use clap::Parser as _;
use clap::error::ErrorKind;

use super::clap_failure::clap_failure;
use super::cli::Cli;
use super::cli_io::CliIo;
use super::color_policy::use_color;
use super::dry_run_output::dry_run_text;
use super::error_output::{write_error, write_note, write_warning};
use crate::core::application::check_run::CheckRun;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::mode::Mode;

/// Parses `args` (the program name first), runs the check and writes its
/// output: help and version to stdout with exit 0 before any settings are
/// read; a clap error or a failed run as `error:` / `hint:` on stderr, exit 2.
pub fn run(args: Vec<OsString>, io: &mut CliIo, use_case: &dyn CheckRun) -> ExitCode {
    let raw: Vec<String> = args
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let color = use_color(&raw, &io.env, io.stderr_is_terminal);
    let stdout_color = use_color(&raw, &io.env, io.stdout_is_terminal);
    match Cli::try_parse_from(args) {
        Ok(cli) => {
            let mut command = cli.to_command(io.cwd.clone(), io.env.clone());
            command.stdout_is_terminal = io.stdout_is_terminal;
            command.stderr_is_terminal = io.stderr_is_terminal;
            if let Err(failure) = read_stdin(&mut command, io) {
                let _ = write_error(io.stderr.as_mut(), &failure, color);
                return ExitCode::Failed;
            }
            let outcome = use_case.run(&command);
            let warned = outcome
                .notes
                .iter()
                .try_for_each(|text| write_note(io.stderr.as_mut(), text, color))
                .and_then(|()| {
                    outcome
                        .warnings
                        .iter()
                        .try_for_each(|text| write_warning(io.stderr.as_mut(), text, color))
                });
            let written = if let Some(failure) = &outcome.failure {
                warned.and_then(|()| write_error(io.stderr.as_mut(), failure, color))
            } else {
                let listing = outcome
                    .listing
                    .as_ref()
                    .map(|listing| dry_run_text(listing, stdout_color))
                    .unwrap_or_default();
                warned
                    .and_then(|()| io.stdout.write_all(outcome.stdout.as_bytes()))
                    .and_then(|()| io.stdout.write_all(listing.as_bytes()))
                    .and_then(|()| io.stdout.write_all(outcome.report.as_bytes()))
                    .and_then(|()| io.stdout.flush())
            };
            if written.is_err() {
                return ExitCode::Failed;
            }
            outcome.exit
        }
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let written = write!(io.stdout, "{error}").and_then(|()| io.stdout.flush());
            if written.is_err() {
                return ExitCode::Failed;
            }
            ExitCode::Passed
        }
        Err(error) => {
            let _ = write_error(io.stderr.as_mut(), &clap_failure(&error), color);
            ExitCode::Failed
        }
    }
}

/// Reads standard input into the run command, only in the stdin mode.
fn read_stdin(command: &mut RunCommand, io: &mut CliIo) -> Result<(), RunFailure> {
    let stdin_mode = command
        .mode
        .as_ref()
        .is_some_and(|chosen| chosen.mode == Mode::Stdin);
    if !stdin_mode {
        return Ok(());
    }
    io.stdin
        .read_to_string(&mut command.stdin)
        .map(|_| ())
        .map_err(|_| RunFailure {
            text: "cannot read the diff from standard input".to_owned(),
            hint: "pipe a unified diff in UTF-8 into smartsa".to_owned(),
        })
}
