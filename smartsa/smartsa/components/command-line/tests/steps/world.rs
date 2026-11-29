use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Arc, Mutex};

use command_line::test_support::fixture_code::FixtureCode;
use command_line::test_support::fixture_settings_source::FixtureSettingsSource;
use command_line::{CliIo, RunCheck, run};
use tempfile::TempDir;

/// How a target runs the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The `cli_slice` binary as a process.
    Slice,
    /// The clap adapter in process.
    Component,
}

/// A stream the in-process run writes and the steps read back.
#[derive(Debug, Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("stream lock").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Shared {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("stream lock").clone()).expect("UTF-8 output")
    }
}

/// One scenario: the settings fixture, the command line, the result.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct CliWorld {
    level: Level,
    dir: TempDir,
    /// The fake settings fixture text; `None` is a folder with no settings file.
    pub fixture: Option<String>,
    /// The rule ids the settings file holds.
    pub rules: Vec<String>,
    pub args: Vec<String>,
    pub stdin: String,
    /// What a Then step compares with, set by a When step.
    pub expected: Vec<String>,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CliWorld {
    fn new() -> Self {
        Self {
            level: crate::LEVEL,
            dir: tempfile::tempdir().expect("temp folder for the scenario"),
            fixture: None,
            rules: Vec::new(),
            args: Vec::new(),
            stdin: String::new(),
            expected: Vec::new(),
            code: None,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    /// The scenario's folder: the run's working folder.
    pub fn folder(&self) -> &std::path::Path {
        self.dir.path()
    }

    /// Runs the command line with `args`, the error stream not a terminal.
    pub fn run(&mut self, args: &[&str]) {
        self.args = args.iter().map(|arg| (*arg).to_owned()).collect();
        match self.level {
            Level::Slice => self.run_binary(),
            Level::Component => self.run_in_process(),
        }
    }

    fn run_binary(&mut self) {
        let mut command = assert_cmd::Command::new(env!("CARGO_BIN_EXE_cli_slice"));
        command
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .current_dir(self.dir.path())
            .args(&self.args)
            .write_stdin(self.stdin.clone());
        if let Some(text) = &self.fixture {
            let path = self.dir.path().join("settings.fixture");
            std::fs::write(&path, text).expect("fixture file");
            command.env("CLI_SLICE_SETTINGS", path);
        }
        let output = command.output().expect("cli_slice runs");
        self.code = output.status.code();
        self.stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
        self.stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    }

    fn run_in_process(&mut self) {
        let stdout = Shared::default();
        let stderr = Shared::default();
        let mut io = CliIo {
            cwd: self.dir.path().to_path_buf(),
            env: BTreeMap::new(),
            stdin: Box::new(std::io::Cursor::new(self.stdin.clone().into_bytes())),
            stdout: Box::new(stdout.clone()),
            stderr: Box::new(stderr.clone()),
            stderr_is_terminal: false,
            stdout_is_terminal: false,
        };
        let source = FixtureSettingsSource::from_text(self.fixture.as_deref());
        let use_case = RunCheck::new(
            Arc::new(source),
            FixtureCode::from_text(self.fixture.as_deref()).ports(),
        );
        let argv = std::iter::once("smartsa".to_owned())
            .chain(self.args.iter().cloned())
            .map(Into::into)
            .collect();
        let exit = run(argv, &mut io, &use_case);
        self.code = Some(i32::from(exit.code()));
        self.stdout = stdout.text();
        self.stderr = stderr.text();
    }
}
