//! Test binary: the clap adapter over a mocked use case that prints the
//! parsed run command (feature `test-bins`).

use command_line::test_support::process_run::process_run;
use command_line::test_support::recording_check_run::RecordingCheckRun;

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(process_run(&RecordingCheckRun))
}
