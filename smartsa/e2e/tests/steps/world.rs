use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use tempfile::TempDir;

use super::code_pieces::CodeState;
use super::install::InstallState;
use super::rule_check::CheckState;
use super::start_rules::StartState;
use super::stub_llm::StubLlm;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// The output of one finished run of the binary under test.
#[derive(Debug, Default)]
pub struct RunOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// One scenario: a fresh temp folder, the env it sets and the last run.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct E2eWorld {
    dir: TempDir,
    env: BTreeMap<String, String>,
    stdin: Option<String>,
    stderr_to_file: bool,
    pub last: Option<RunOutput>,
    /// The git repository, settings rules and expectations of a code-pieces scenario.
    pub code: CodeState,
    /// The stub model server of a rule-check scenario.
    pub llm: Option<StubLlm>,
    /// What a rule-check scenario remembers between runs.
    pub check: CheckState,
    /// The samples and manifest of a start-rules scenario.
    pub start: StartState,
    /// The stub release server and setup of an install scenario.
    pub install: InstallState,
}

impl E2eWorld {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("temp folder for the scenario"),
            env: BTreeMap::new(),
            stdin: None,
            stderr_to_file: false,
            last: None,
            code: CodeState::default(),
            llm: None,
            check: CheckState::default(),
            start: StartState::default(),
            install: InstallState::default(),
        }
    }

    /// Writes `text` to `name` inside the scenario folder.
    pub fn write_file(&self, name: &str, text: &str) {
        let path = self.dir.path().join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("folder for the file");
        }
        fs::write(path, text).expect("write the file");
    }

    /// Copies the fixture `fixture` to `name` inside the scenario folder.
    pub fn copy_fixture(&self, fixture: &str, name: &str) {
        self.write_file(name, &fixture_text(fixture));
    }

    /// Writes the fixture `fixture` to `name` with the line `from` replaced by `to`.
    pub fn write_fixture_with(&self, fixture: &str, name: &str, from: &str, to: &str) {
        let text = fixture_text(fixture);
        assert!(text.contains(from), "fixture {fixture} has no {from:?}");
        self.write_file(name, &text.replacen(from, to, 1));
    }

    /// The stdout line of the last run that starts with `<key>: `.
    pub fn stdout_line(&self, key: &str) -> String {
        let prefix = format!("{key}: ");
        let out = self.output();
        out.stdout
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("stdout has no line {prefix:?}:\n{}", out.stdout))
            .to_owned()
    }

    /// Copies a file of the repository (path from the repository root) into the scenario folder.
    pub fn copy_repo_file(&self, repo_path: &str, name: &str) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = fs::read_to_string(root.join(repo_path)).expect("read the repository file");
        self.write_file(name, &text);
    }

    /// The scenario folder.
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Feeds `text` to the next run's standard input.
    pub fn set_stdin(&mut self, text: &str) {
        self.stdin = Some(text.to_owned());
    }

    pub fn set_env(&mut self, key: &str, value: &str) {
        self.env.insert(key.to_owned(), value.to_owned());
    }

    /// The value the scenario set for the variable `key`.
    pub fn env_value(&self, key: &str) -> Option<String> {
        self.env.get(key).cloned()
    }

    /// Feeds the fixture `fixture` to the next run's standard input.
    pub fn set_stdin_fixture(&mut self, fixture: &str) {
        self.stdin = Some(fixture_text(fixture));
    }

    pub fn send_stderr_to_file(&mut self) {
        self.stderr_to_file = true;
    }

    /// Runs the binary named by `SUT_BIN` with `args`, in the scenario folder,
    /// with only `PATH` and the scenario's variables in its environment.
    pub fn run(&mut self, args: &[String]) {
        let bin = std::env::var("SUT_BIN").expect("SUT_BIN names the smartsa binary");
        let mut command = Command::new(bin);
        command.args(args).current_dir(self.dir.path()).env_clear();
        if let Ok(path) = std::env::var("PATH") {
            command.env("PATH", path);
        }
        command.envs(&self.env);
        command.stdin(if self.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        command.stdout(Stdio::piped());
        let stderr_file = self.stderr_to_file.then(|| self.dir.path().join(".stderr"));
        match &stderr_file {
            Some(path) => command.stderr(fs::File::create(path).expect("stderr file")),
            None => command.stderr(Stdio::piped()),
        };
        let mut child = command.spawn().expect("start the binary under test");
        if let Some(text) = &self.stdin
            && let Some(mut stdin) = child.stdin.take()
        {
            stdin.write_all(text.as_bytes()).expect("write stdin");
        }
        let output = child
            .wait_with_output()
            .expect("wait for the binary under test");
        let stderr = match stderr_file {
            Some(path) => read_lossy(&path),
            None => String::from_utf8_lossy(&output.stderr).into_owned(),
        };
        self.last = Some(RunOutput {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr,
        });
    }

    pub fn output(&self) -> &RunOutput {
        self.last.as_ref().expect("a run happened in this scenario")
    }
}

fn fixture_text(fixture: &str) -> String {
    fs::read_to_string(Path::new(FIXTURES).join(fixture)).expect("read the fixture")
}

fn read_lossy(path: &Path) -> String {
    String::from_utf8_lossy(&fs::read(path).expect("read the stderr file")).into_owned()
}
