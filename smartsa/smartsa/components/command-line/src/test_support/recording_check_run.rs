use std::fmt::Write as _;

use crate::core::application::check_run::CheckRun;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::run_outcome::RunOutcome;
use crate::core::domain::exit_code::ExitCode;

/// The environment variable that makes the canned run fail.
pub const FAIL_VAR: &str = "CLI_IT_FAIL";

/// A mocked use case: prints the parsed run command, one field per line,
/// and passes — or fails with a canned error when `CLI_IT_FAIL` is set.
#[derive(Debug, Clone, Copy, Default)]
pub struct RecordingCheckRun;

impl CheckRun for RecordingCheckRun {
    fn run(&self, command: &RunCommand) -> RunOutcome {
        if command.env.contains_key(FAIL_VAR) {
            return RunOutcome {
                exit: ExitCode::Failed,
                stdout: String::new(),
                listing: None,
                failure: Some(RunFailure {
                    text: "canned failure".into(),
                    hint: "canned hint".into(),
                }),
            };
        }
        RunOutcome {
            exit: ExitCode::Passed,
            stdout: record(command),
            listing: None,
            failure: None,
        }
    }
}

fn record(command: &RunCommand) -> String {
    let mut out = String::new();
    match &command.mode {
        Some(chosen) => {
            let _ = writeln!(out, "mode: {} ({})", chosen.mode.text(), chosen.flag);
        }
        None => out.push_str("mode: none\n"),
    }
    for setting in &command.settings {
        let _ = writeln!(
            out,
            "setting: {} {}={}",
            setting.flag, setting.key, setting.value
        );
    }
    for set in &command.sets {
        let _ = writeln!(out, "set: {set}");
    }
    let _ = writeln!(
        out,
        "config: {}",
        command.config.as_deref().unwrap_or("none")
    );
    let _ = writeln!(out, "rules: {}", command.rules.join(", "));
    let _ = writeln!(out, "skip_rules: {}", command.skip_rules.join(", "));
    let _ = writeln!(out, "print_config: {}", command.print_config);
    out
}
