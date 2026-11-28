//! Test binary: the clap adapter, the real check run and a fake settings
//! source read from the fixture file `CLI_SLICE_SETTINGS` names; no such
//! file is a project with no settings file (feature `test-bins`).

use std::sync::Arc;

use command_line::RunCheck;
use command_line::test_support::fixture_code::FixtureCode;
use command_line::test_support::fixture_settings_source::FixtureSettingsSource;
use command_line::test_support::process_run::process_run;

const FIXTURE_VAR: &str = "CLI_SLICE_SETTINGS";

fn main() -> std::process::ExitCode {
    let text = std::env::var(FIXTURE_VAR)
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok());
    let source = FixtureSettingsSource::from_text(text.as_deref());
    let use_case = RunCheck::new(
        Arc::new(source),
        FixtureCode::from_text(text.as_deref()).ports(),
    );
    std::process::ExitCode::from(process_run(&use_case))
}
