use std::io::IsTerminal;

use crate::adapters::primary::cli::clap::cli_io::CliIo;
use crate::adapters::primary::cli::clap::run::run;
use crate::core::application::check_run::CheckRun;

/// Runs the clap adapter over the real process: its arguments, folder,
/// environment and streams. Returns the process exit code.
#[must_use]
pub fn process_run(use_case: &dyn CheckRun) -> u8 {
    let mut io = CliIo {
        cwd: std::env::current_dir().unwrap_or_default(),
        env: std::env::vars().collect(),
        stdin: Box::new(std::io::stdin()),
        stdout: Box::new(std::io::stdout()),
        stderr: Box::new(std::io::stderr()),
        stderr_is_terminal: std::io::stderr().is_terminal(),
        stdout_is_terminal: std::io::stdout().is_terminal(),
    };
    run(std::env::args_os().collect(), &mut io, use_case).code()
}
