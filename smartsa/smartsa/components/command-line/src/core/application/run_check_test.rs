use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::RunCheck;
use crate::core::application::changed_code::MockChangedCode;
use crate::core::application::check_run::CheckRun;
use crate::core::application::chosen_mode::ChosenMode;
use crate::core::application::code_cutting::MockCodeCutting;
use crate::core::application::pair_checking::{CheckInput, CheckOutput, PairChecking};
use crate::core::application::reporting::{ProgressSteps, ReportInput, Reporting, WrittenReport};
use crate::core::application::rule_selection::MockRuleSelection;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::run_ports::RunPorts;
use crate::core::application::settings_source::MockSettingsSource;
use crate::core::application::settings_view::{MockSettingsView, SettingsView};
use crate::core::application::stats_log::StatsLog;
use crate::core::application::working_tree::MockWorkingTree;
use crate::core::domain::changed_file::{ChangedFile, ChangedFiles};
use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::finding::Finding;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::scope::Scope;
use crate::core::domain::stats_record::StatsRecord;

/// A view whose base is `base` from `origin`, printing the mode line it gets.
fn view(base: &str, origin: &str) -> MockSettingsView {
    view_with(base, origin, vec![rule("N01")])
}

/// As [`view`], with `rules` turned on.
fn view_with(base: &str, origin: &str, rules: Vec<RuleFilter>) -> MockSettingsView {
    let mut view = MockSettingsView::new();
    let base = (base.to_owned(), origin.to_owned());
    view.expect_base().return_const(base);
    view.expect_print()
        .returning(|line, origin| format!("mode: {line}  # from {origin}\nsettings.parallel: 1\n"));
    view.expect_exclude_paths()
        .returning(|| vec!["**/generated/**".to_owned()]);
    view.expect_lines()
        .return_const(LineLimit { min: 3, max: 120 });
    view.expect_rules().returning(move || rules.clone());
    view.expect_check_config().returning(|| CheckConfig {
        model: "qwen".into(),
        api_key_env: "SMARTSA_API_KEY".into(),
        fail_on: "error".into(),
        color: "never".into(),
        ..CheckConfig::default()
    });
    view
}

fn rule(id: &str) -> RuleFilter {
    RuleFilter {
        id: id.into(),
        name: format!("rule {id}"),
        scope: "method".into(),
        votes: 1,
        ..RuleFilter::default()
    }
}

fn source_with(base: &'static str, origin: &'static str) -> MockSettingsSource {
    let mut source = MockSettingsSource::new();
    source
        .expect_load()
        .times(1)
        .returning(move |_| Ok(Box::new(view(base, origin)) as Box<dyn SettingsView>));
    source
}

/// Ports a print-config run must never call.
fn idle_ports() -> RunPorts {
    let mut changed = MockChangedCode::new();
    changed.expect_read().never();
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting.expect_cut().never();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().never();
    ports(changed, cutting, selection)
}

fn ports(
    changed: MockChangedCode,
    cutting: MockCodeCutting,
    selection: MockRuleSelection,
) -> RunPorts {
    RunPorts {
        changed: Arc::new(changed),
        cutting: Arc::new(cutting),
        selection: Arc::new(selection),
        working_tree: Arc::new(MockWorkingTree::new()),
        checking: Arc::new(FakeChecking::answering(Ok(CheckOutput::default()))),
        reporting: Arc::new(FakeReporting::default()),
        stats: Arc::new(NoStats),
    }
}

/// A stats log a run with the stats off never calls.
struct NoStats;

impl StatsLog for NoStats {
    fn append(&self, path: &Path, _records: &[StatsRecord]) -> Result<(), String> {
        panic!("stats written to {} with the stats off", path.display())
    }
}

/// A check that records its inputs and gives a canned result.
struct FakeChecking {
    result: Result<CheckOutput, RunFailure>,
    seen: Mutex<Vec<CheckInput>>,
}

impl FakeChecking {
    fn answering(result: Result<CheckOutput, RunFailure>) -> Self {
        Self {
            result,
            seen: Mutex::new(Vec::new()),
        }
    }

    fn seen(&self) -> Vec<CheckInput> {
        self.seen
            .lock()
            .map(|seen| seen.clone())
            .unwrap_or_default()
    }
}

impl PairChecking for FakeChecking {
    fn check(
        &self,
        input: &CheckInput,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckOutput, RunFailure> {
        if let Ok(mut seen) = self.seen.lock() {
            seen.push(input.clone());
        }
        for item in &input.items {
            step(&item.rule.id, &item.piece.path);
        }
        self.result.clone()
    }
}

/// A report writer that records what it is asked to write.
#[derive(Default)]
struct FakeReporting {
    fails: bool,
    written: Mutex<Vec<ReportInput>>,
    steps: Arc<Mutex<Vec<String>>>,
}

impl FakeReporting {
    fn written(&self) -> Vec<ReportInput> {
        self.written.lock().map(|w| w.clone()).unwrap_or_default()
    }

    fn steps(&self) -> Vec<String> {
        self.steps.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

struct RecordedSteps(Arc<Mutex<Vec<String>>>);

impl RecordedSteps {
    fn push(&self, line: String) {
        if let Ok(mut steps) = self.0.lock() {
            steps.push(line);
        }
    }
}

impl ProgressSteps for RecordedSteps {
    fn start(&mut self, total: u64) {
        self.push(format!("start {total}"));
    }

    fn step(&mut self, rule: &str, path: &str) {
        self.push(format!("step {rule} {path}"));
    }

    fn finish(&mut self) {
        self.push("finish".to_owned());
    }
}

impl Reporting for FakeReporting {
    fn progress(&self, _stderr_is_terminal: bool) -> Box<dyn ProgressSteps> {
        Box::new(RecordedSteps(self.steps.clone()))
    }

    fn write(&self, input: &ReportInput) -> Result<WrittenReport, RunFailure> {
        if let Ok(mut written) = self.written.lock() {
            written.push(input.clone());
        }
        Ok(WrittenReport {
            text: format!("report of {} findings\n", input.findings.len()),
            fails: self.fails,
        })
    }
}

fn print_config() -> RunCommand {
    RunCommand {
        print_config: true,
        ..RunCommand::default()
    }
}

fn dry_run() -> RunCommand {
    RunCommand {
        dry_run: true,
        cwd: PathBuf::from("/project"),
        ..RunCommand::default()
    }
}

fn changed_file() -> ChangedFile {
    ChangedFile {
        path: "src/a.go".into(),
        text: "package a\n".into(),
        changed_lines: vec![4],
        whole_file: false,
        before_text: None,
        message: None,
        old_path: None,
    }
}

fn method_piece() -> Piece {
    Piece {
        path: "src/a.go".into(),
        language: "go".into(),
        scope: Scope::Method,
        name: "Total".into(),
        text: "func Total() {}".into(),
        first_line: 3,
        last_line: 9,
        changed_lines: vec![4],
        facts: PieceFacts::default(),
        before: None,
        message: None,
        short: None,
    }
}

/// A check whose settings have the base `main` from `default`.
fn main_check(ports: RunPorts) -> RunCheck {
    RunCheck::new(Arc::new(source_with("main", "default")), ports)
}

/// Changed code that reads [`changed_file`] and cuts it into [`method_piece`].
fn one_method_code() -> (MockChangedCode, MockCodeCutting) {
    let mut changed = MockChangedCode::new();
    changed.expect_read().returning(|_, _, _, _| {
        Ok(ChangedFiles {
            files: vec![changed_file()],
            deleted: Vec::new(),
        })
    });
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting.expect_cut().returning(|_| vec![method_piece()]);
    (changed, cutting)
}

/// A cut that gives no piece and a selection that pairs nothing.
fn cut_and_select_nothing() -> (MockCodeCutting, MockRuleSelection) {
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting.expect_cut().returning(|_| Vec::new());
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| Ok(Vec::new()));
    (cutting, selection)
}

/// Runs a dry run and checks it fails with [`failure`] of `text`, listing nothing.
fn assert_dry_run_fails(check: &RunCheck, text: &str) {
    let outcome = check.run(&dry_run());

    assert_eq!(outcome.exit, ExitCode::Failed);
    assert_eq!(outcome.listing, None);
    assert_eq!(outcome.failure, Some(failure(text)));
}

fn chosen(mode: Mode, flag: &str) -> ChosenMode {
    ChosenMode {
        mode,
        flag: flag.into(),
    }
}

fn failure(text: &str) -> RunFailure {
    RunFailure {
        text: text.into(),
        hint: format!("hint for {text}"),
    }
}

#[test]
fn no_mode_prints_the_branch_against_the_base_with_its_origin() {
    let check = RunCheck::new(
        Arc::new(source_with("develop", "env SMARTSA_BASE")),
        idle_ports(),
    );

    let outcome = check.run(&print_config());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(
        outcome.stdout,
        "mode: branch against develop  # from env SMARTSA_BASE\nsettings.parallel: 1\n"
    );
    assert_eq!(outcome.failure, None);
}

#[test]
fn a_mode_option_prints_its_text_from_the_option() {
    let check = RunCheck::new(Arc::new(source_with("main", "default")), idle_ports());
    let command = RunCommand {
        mode: Some(chosen(Mode::Stdin, "--diff-file")),
        ..print_config()
    };

    let outcome = check.run(&command);

    assert!(
        outcome
            .stdout
            .starts_with("mode: diff from standard input  # from flag --diff-file\n"),
        "{}",
        outcome.stdout
    );
}

/// Changed code with one Go method and the one pair of it with rule N01.
fn one_pair_ports(checking: Arc<FakeChecking>, reporting: Arc<FakeReporting>) -> RunPorts {
    let (changed, cutting) = one_method_code();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| {
        Ok(vec![Pair {
            piece: 0,
            rule_id: "N01".into(),
            rule_name: "rule N01".into(),
            votes: 1,
            pairing: None,
            short: false,
        }])
    });
    RunPorts {
        checking,
        reporting,
        ..ports(changed, cutting, selection)
    }
}

fn found() -> Finding {
    Finding {
        path: "src/a.go".into(),
        line: 4,
        column: 2,
        severity: "error".into(),
        rule_id: "N01".into(),
        rule_name: "rule N01".into(),
        place: String::new(),
        quote: "x = 0".into(),
        reason: "resets x".into(),
        pair: None,
    }
}

#[test]
fn a_run_checks_each_pair_and_writes_the_report() {
    let checking = Arc::new(FakeChecking::answering(Ok(CheckOutput {
        findings: vec![found()],
        calls: 1,
        warnings: vec!["the result cache is broken".into()],
        ..CheckOutput::default()
    })));
    let reporting = Arc::new(FakeReporting {
        fails: true,
        ..FakeReporting::default()
    });
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        one_pair_ports(checking.clone(), reporting.clone()),
    );

    let outcome = check.run(&RunCommand {
        cwd: PathBuf::from("/project"),
        ..RunCommand::default()
    });

    assert_eq!(outcome.exit, ExitCode::Findings);
    assert_eq!(outcome.failure, None);
    assert_eq!(outcome.report, "report of 1 findings\n");
    assert_eq!(outcome.warnings, ["the result cache is broken"]);
    let seen = checking.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].cwd, PathBuf::from("/project"));
    assert_eq!(seen[0].items.len(), 1);
    assert_eq!(seen[0].items[0].piece, method_piece());
    assert_eq!(seen[0].items[0].rule.id, "N01");
    let written = reporting.written();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].mode, "branch against main");
    assert_eq!(
        (written[0].files, written[0].pieces, written[0].rules),
        (1, 1, 1)
    );
    assert_eq!(written[0].model, "qwen");
    assert_eq!(written[0].findings, [found()]);
    assert_eq!(written[0].calls, 1);
    assert_eq!(
        reporting.steps(),
        ["start 1", "step N01 src/a.go", "finish"]
    );
}

#[test]
fn a_run_sends_the_key_from_the_named_environment_variable() {
    let checking = Arc::new(FakeChecking::answering(Ok(CheckOutput::default())));
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        one_pair_ports(checking.clone(), Arc::new(FakeReporting::default())),
    );

    check.run(&RunCommand {
        env: [("SMARTSA_API_KEY".to_owned(), "sk-test-0000".to_owned())].into(),
        ..RunCommand::default()
    });

    assert_eq!(checking.seen()[0].api_key.as_deref(), Some("sk-test-0000"));
}

#[test]
fn a_run_with_no_pair_asks_nothing_and_reports_no_findings() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .returning(|_, _, _, _| Ok(ChangedFiles::default()));
    let (cutting, selection) = cut_and_select_nothing();
    let checking = Arc::new(FakeChecking::answering(Ok(CheckOutput::default())));
    let reporting = Arc::new(FakeReporting::default());
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        RunPorts {
            checking: checking.clone(),
            reporting: reporting.clone(),
            ..ports(changed, cutting, selection)
        },
    );

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.report, "report of 0 findings\n");
    assert_eq!(checking.seen().len(), 0);
    let written = reporting.written();
    assert_eq!(written.len(), 1);
    assert_eq!((written[0].pieces, written[0].calls), (0, 0));
}

#[test]
fn a_check_failure_fails_the_run_with_its_text_and_hint() {
    let checking = Arc::new(FakeChecking::answering(Err(failure(
        "cannot reach the LLM server at http://localhost:11434/v1",
    ))));
    let reporting = Arc::new(FakeReporting::default());
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        one_pair_ports(checking, reporting.clone()),
    );

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Failed);
    assert_eq!(
        outcome.failure,
        Some(failure(
            "cannot reach the LLM server at http://localhost:11434/v1"
        ))
    );
    assert_eq!(reporting.written().len(), 0);
}

#[test]
fn a_settings_error_exits_two_with_its_text_and_hint() {
    let mut source = MockSettingsSource::new();
    source.expect_load().returning(|_| {
        Err(RunFailure {
            text: "smartsa.yaml: rules.N01.severity: bad value fatal".into(),
            hint: "use one of: error, warning, hint".into(),
        })
    });
    let check = RunCheck::new(Arc::new(source), idle_ports());

    let outcome = check.run(&print_config());

    assert_eq!(outcome.exit, ExitCode::Failed);
    assert_eq!(outcome.stdout, "");
    assert_eq!(
        outcome.failure,
        Some(RunFailure {
            text: "smartsa.yaml: rules.N01.severity: bad value fatal".into(),
            hint: "use one of: error, warning, hint".into(),
        })
    );
}

#[test]
fn an_unknown_rule_id_from_the_source_keeps_its_hint() {
    let mut source = MockSettingsSource::new();
    source
        .expect_load()
        .withf(|command| command.skip_rules == ["X99"])
        .returning(|_| {
            Err(RunFailure {
                text: "unknown rule X99".into(),
                hint: "use one of: N01, D01".into(),
            })
        });
    let check = RunCheck::new(Arc::new(source), idle_ports());
    let command = RunCommand {
        skip_rules: vec!["X99".into()],
        ..RunCommand::default()
    };

    let outcome = check.run(&command);

    assert_eq!(outcome.exit, ExitCode::Failed);
    let failure = outcome.failure.unwrap_or(RunFailure {
        text: String::new(),
        hint: String::new(),
    });
    assert_eq!(failure.text, "unknown rule X99");
    assert_eq!(failure.hint, "use one of: N01, D01");
}

#[test]
fn a_dry_run_reads_cuts_selects_and_lists_the_pairs() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .withf(|cwd, mode, stdin, exclude| {
            cwd == Path::new("/project")
                && *mode == Mode::LastCommit
                && stdin.is_empty()
                && exclude == ["**/generated/**"]
        })
        .times(1)
        .returning(|_, _, _, _| {
            Ok(ChangedFiles {
                files: vec![changed_file()],
                deleted: Vec::new(),
            })
        });
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting
        .expect_cut()
        .withf(|files| files == [changed_file()])
        .times(1)
        .returning(|_| vec![method_piece()]);
    let mut selection = MockRuleSelection::new();
    selection
        .expect_select()
        .withf(|choice, pieces| {
            choice.rules == [rule("N01")]
                && choice.lines == LineLimit { min: 3, max: 120 }
                && pieces == [method_piece()]
        })
        .times(1)
        .returning(|_, _| {
            Ok(vec![Pair {
                piece: 0,
                rule_id: "N01".into(),
                rule_name: "rule N01".into(),
                votes: 3,
                pairing: None,
                short: false,
            }])
        });
    let check = main_check(ports(changed, cutting, selection));
    let command = RunCommand {
        mode: Some(chosen(Mode::LastCommit, "--last-commit")),
        ..dry_run()
    };

    let outcome = check.run(&command);

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.failure, None);
    let listing = outcome.listing.unwrap_or_else(|| {
        crate::core::domain::dry_run_listing::DryRunListing::new(String::new(), &[], &[])
    });
    assert_eq!(listing.mode, "the last commit");
    assert_eq!(listing.counts.pairs, 1);
    assert_eq!(listing.counts.model_calls, 3);
    assert_eq!(listing.files.len(), 1);
    assert_eq!(listing.files[0].path, "src/a.go");
}

#[test]
fn a_dry_run_with_no_mode_checks_the_branch_against_the_base() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .withf(|_, mode, _, _| {
            *mode
                == Mode::Base {
                    base: "develop".into(),
                }
        })
        .times(1)
        .returning(|_, _, _, _| Ok(ChangedFiles::default()));
    let (cutting, selection) = cut_and_select_nothing();
    let check = RunCheck::new(
        Arc::new(source_with("develop", "smartsa.yaml")),
        ports(changed, cutting, selection),
    );

    let outcome = check.run(&dry_run());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(
        outcome.listing.map(|listing| listing.mode),
        Some("branch against develop".to_owned())
    );
}

#[test]
fn a_dry_run_passes_the_stdin_text_to_the_changed_code() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .withf(|_, mode, stdin, _| *mode == Mode::Stdin && stdin == "--- a/x\n")
        .times(1)
        .returning(|_, _, _, _| Ok(ChangedFiles::default()));
    let (cutting, selection) = cut_and_select_nothing();
    let check = main_check(ports(changed, cutting, selection));
    let command = RunCommand {
        mode: Some(chosen(Mode::Stdin, "--diff-file")),
        stdin: "--- a/x\n".into(),
        ..dry_run()
    };

    let outcome = check.run(&command);

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert!(outcome.listing.is_some());
}

#[test]
fn a_changed_code_error_fails_the_dry_run() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .returning(|_, _, _, _| Err(failure("/project is not a git repository")));
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting.expect_cut().never();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().never();
    let check = main_check(ports(changed, cutting, selection));

    assert_dry_run_fails(&check, "/project is not a git repository");
}

#[test]
fn a_rule_selection_error_fails_the_dry_run() {
    let (changed, cutting) = one_method_code();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| {
        Err(failure(
            "rule N01: bad regex at rules.N01.language_sets[0].name_regex",
        ))
    });
    let check = main_check(ports(changed, cutting, selection));

    assert_dry_run_fails(
        &check,
        "rule N01: bad regex at rules.N01.language_sets[0].name_regex",
    );
}

const NO_RULE_NOTE: &str =
    "no rule is on; turn rules on with settings.rules, e.g. rules: [N01] or rules: [N]";

/// A source whose view turns on no rule.
fn source_with_no_rule() -> MockSettingsSource {
    let mut source = MockSettingsSource::new();
    source.expect_load().returning(|_| {
        Ok(Box::new(view_with("main", "default", Vec::new())) as Box<dyn SettingsView>)
    });
    source
}

/// Changed code with one Go method and a selection that pairs nothing.
fn no_pair_ports(reporting: Arc<FakeReporting>) -> RunPorts {
    let (changed, cutting) = one_method_code();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| Ok(Vec::new()));
    RunPorts {
        reporting,
        ..ports(changed, cutting, selection)
    }
}

#[test]
fn a_check_run_with_no_rule_on_notes_it_and_reports_no_findings() {
    let reporting = Arc::new(FakeReporting::default());
    let check = RunCheck::new(
        Arc::new(source_with_no_rule()),
        no_pair_ports(reporting.clone()),
    );

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.failure, None);
    assert_eq!(outcome.notes, [NO_RULE_NOTE]);
    assert_eq!(outcome.report, "report of 0 findings\n");
    assert_eq!(reporting.written().len(), 1);
}

#[test]
fn a_dry_run_with_no_rule_on_notes_it_and_lists_no_pair() {
    let check = RunCheck::new(
        Arc::new(source_with_no_rule()),
        no_pair_ports(Arc::new(FakeReporting::default())),
    );

    let outcome = check.run(&dry_run());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.notes, [NO_RULE_NOTE]);
    assert_eq!(outcome.listing.map(|listing| listing.counts.pairs), Some(0));
}

#[test]
fn a_run_with_a_rule_on_writes_no_note() {
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        no_pair_ports(Arc::new(FakeReporting::default())),
    );

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert!(outcome.notes.is_empty(), "{:?}", outcome.notes);
}

#[test]
fn printing_the_settings_with_no_rule_on_writes_no_note() {
    let check = RunCheck::new(Arc::new(source_with_no_rule()), idle_ports());

    let outcome = check.run(&print_config());

    assert!(outcome.notes.is_empty(), "{:?}", outcome.notes);
}

/// A two-file rule T17 over a Go test with no candidate pair file.
fn no_pair_file_run(verbose: bool) -> (super::RunOutcome, Arc<FakeChecking>) {
    let mut source = MockSettingsSource::new();
    source.expect_load().returning(|_| {
        let two_file = RuleFilter {
            pair: Some("tested_code".into()),
            ..rule("T17")
        };
        Ok(Box::new(view_with("main", "default", vec![two_file])) as Box<dyn SettingsView>)
    });
    let mut changed = MockChangedCode::new();
    changed.expect_read().returning(|_, _, _, _| {
        Ok(ChangedFiles {
            files: vec![changed_file()],
            deleted: Vec::new(),
        })
    });
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|_| None);
    cutting.expect_cut().returning(|_| {
        vec![Piece {
            name: "TestTotal".into(),
            ..method_piece()
        }]
    });
    cutting
        .expect_pair_candidates()
        .returning(|_, _, _| Vec::new());
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| {
        Ok(vec![Pair {
            piece: 0,
            rule_id: "T17".into(),
            rule_name: "rule T17".into(),
            votes: 1,
            pairing: None,
            short: false,
        }])
    });
    let checking = Arc::new(FakeChecking::answering(Ok(CheckOutput::default())));
    let check = RunCheck::new(
        Arc::new(source),
        RunPorts {
            checking: checking.clone(),
            ..ports(changed, cutting, selection)
        },
    );
    let outcome = check.run(&RunCommand {
        verbose,
        ..RunCommand::default()
    });
    (outcome, checking)
}

#[test]
fn a_verbose_run_notes_a_test_with_no_pair_and_asks_nothing() {
    let (outcome, checking) = no_pair_file_run(true);

    assert_eq!(
        outcome.notes,
        ["T17 skipped src/a.go:3 TestTotal: no pair file"]
    );
    assert_eq!(checking.seen(), vec![]);
}

#[test]
fn a_run_out_of_verbose_mode_notes_no_test_with_no_pair() {
    let (outcome, _) = no_pair_file_run(false);

    assert!(outcome.notes.is_empty(), "{:?}", outcome.notes);
}
