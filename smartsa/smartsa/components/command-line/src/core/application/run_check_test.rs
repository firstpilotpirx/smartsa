use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::RunCheck;
use crate::core::application::changed_code::MockChangedCode;
use crate::core::application::check_run::CheckRun;
use crate::core::application::chosen_mode::ChosenMode;
use crate::core::application::code_cutting::MockCodeCutting;
use crate::core::application::dry_run_ports::DryRunPorts;
use crate::core::application::rule_selection::MockRuleSelection;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::MockSettingsSource;
use crate::core::application::settings_view::{MockSettingsView, SettingsView};
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::scope::Scope;

/// A view whose base is `base` from `origin`, printing the mode line it gets.
fn view(base: &str, origin: &str) -> MockSettingsView {
    let mut view = MockSettingsView::new();
    let base = (base.to_owned(), origin.to_owned());
    view.expect_base().return_const(base);
    view.expect_print()
        .returning(|line, origin| format!("mode: {line}  # from {origin}\nsettings.parallel: 1\n"));
    view.expect_exclude_paths()
        .returning(|| vec!["**/generated/**".to_owned()]);
    view.expect_lines()
        .return_const(LineLimit { min: 3, max: 120 });
    view.expect_rules().returning(|| vec![rule("N01")]);
    view
}

fn rule(id: &str) -> RuleFilter {
    RuleFilter {
        id: id.into(),
        name: format!("rule {id}"),
        enabled: true,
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

/// Ports a run without a dry run must never call.
fn idle_ports() -> DryRunPorts {
    let mut changed = MockChangedCode::new();
    changed.expect_read().never();
    let mut cutting = MockCodeCutting::new();
    cutting.expect_cut().never();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().never();
    ports(changed, cutting, selection)
}

fn ports(
    changed: MockChangedCode,
    cutting: MockCodeCutting,
    selection: MockRuleSelection,
) -> DryRunPorts {
    DryRunPorts {
        changed: Arc::new(changed),
        cutting: Arc::new(cutting),
        selection: Arc::new(selection),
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
        mode: Some(ChosenMode {
            mode: Mode::Stdin,
            flag: "--diff-file".into(),
        }),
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

#[test]
fn a_passing_run_exits_zero_with_empty_output() {
    let check = RunCheck::new(Arc::new(source_with("main", "default")), idle_ports());

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.listing, None);
    assert_eq!(outcome.failure, None);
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
        .withf(|command| command.rules == ["X99"])
        .returning(|_| {
            Err(RunFailure {
                text: "unknown rule X99".into(),
                hint: "use one of: N01, D01".into(),
            })
        });
    let check = RunCheck::new(Arc::new(source), idle_ports());
    let command = RunCommand {
        rules: vec!["X99".into()],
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
        .returning(|_, _, _, _| Ok(vec![changed_file()]));
    let mut cutting = MockCodeCutting::new();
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
                && choice.only_rules == ["N01"]
                && choice.skip_rules == ["D01"]
                && pieces == [method_piece()]
        })
        .times(1)
        .returning(|_, _| {
            Ok(vec![Pair {
                piece: 0,
                rule_id: "N01".into(),
                rule_name: "rule N01".into(),
                votes: 3,
            }])
        });
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        ports(changed, cutting, selection),
    );
    let command = RunCommand {
        mode: Some(ChosenMode {
            mode: Mode::LastCommit,
            flag: "--last-commit".into(),
        }),
        rules: vec!["N01".into()],
        skip_rules: vec!["D01".into()],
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
        .returning(|_, _, _, _| Ok(Vec::new()));
    let mut cutting = MockCodeCutting::new();
    cutting.expect_cut().returning(|_| Vec::new());
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| Ok(Vec::new()));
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
        .returning(|_, _, _, _| Ok(Vec::new()));
    let mut cutting = MockCodeCutting::new();
    cutting.expect_cut().returning(|_| Vec::new());
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| Ok(Vec::new()));
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        ports(changed, cutting, selection),
    );
    let command = RunCommand {
        mode: Some(ChosenMode {
            mode: Mode::Stdin,
            flag: "--diff-file".into(),
        }),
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
    cutting.expect_cut().never();
    let mut selection = MockRuleSelection::new();
    selection.expect_select().never();
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        ports(changed, cutting, selection),
    );

    let outcome = check.run(&dry_run());

    assert_eq!(outcome.exit, ExitCode::Failed);
    assert_eq!(outcome.listing, None);
    assert_eq!(
        outcome.failure,
        Some(failure("/project is not a git repository"))
    );
}

#[test]
fn a_rule_selection_error_fails_the_dry_run() {
    let mut changed = MockChangedCode::new();
    changed
        .expect_read()
        .returning(|_, _, _, _| Ok(vec![changed_file()]));
    let mut cutting = MockCodeCutting::new();
    cutting.expect_cut().returning(|_| vec![method_piece()]);
    let mut selection = MockRuleSelection::new();
    selection.expect_select().returning(|_, _| {
        Err(failure(
            "rule N01: bad regex at rules.N01.language_sets[0].name_regex",
        ))
    });
    let check = RunCheck::new(
        Arc::new(source_with("main", "default")),
        ports(changed, cutting, selection),
    );

    let outcome = check.run(&dry_run());

    assert_eq!(outcome.exit, ExitCode::Failed);
    assert_eq!(outcome.listing, None);
    assert_eq!(
        outcome.failure,
        Some(failure(
            "rule N01: bad regex at rules.N01.language_sets[0].name_regex"
        ))
    );
}
