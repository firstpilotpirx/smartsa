use std::ffi::OsString;
use std::io::Write as _;

use clap::Parser as _;
use clap::error::ErrorKind;

use super::clap_failure::clap_failure;
use super::cli::Cli;
use super::cli_io::CliIo;
use super::color_policy::use_color;
use super::error_output::write_error;
use crate::core::application::check_run::CheckRun;
use crate::core::domain::exit_code::ExitCode;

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
    match Cli::try_parse_from(args) {
        Ok(cli) => {
            let outcome = use_case.run(&cli.to_command(io.cwd.clone(), io.env.clone()));
            let written = match &outcome.failure {
                Some(failure) => write_error(io.stderr.as_mut(), failure, color),
                None => io
                    .stdout
                    .write_all(outcome.stdout.as_bytes())
                    .and_then(|()| io.stdout.flush()),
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
