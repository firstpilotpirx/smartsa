use std::sync::Arc;

use super::RunCheck;
use crate::core::application::check_run::CheckRun;
use crate::core::application::chosen_mode::ChosenMode;
use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::MockSettingsSource;
use crate::core::application::settings_view::{MockSettingsView, SettingsView};
use crate::core::domain::exit_code::ExitCode;
use crate::core::domain::mode::Mode;

/// A view whose base is `base` from `origin`, printing the mode line it gets.
fn view(base: &str, origin: &str) -> Box<dyn SettingsView> {
    let mut view = MockSettingsView::new();
    let base = (base.to_owned(), origin.to_owned());
    view.expect_base().return_const(base);
    view.expect_print()
        .returning(|line, origin| format!("mode: {line}  # from {origin}\nsettings.parallel: 1\n"));
    Box::new(view)
}

fn source_with(base: &'static str, origin: &'static str) -> MockSettingsSource {
    let mut source = MockSettingsSource::new();
    source
        .expect_load()
        .times(1)
        .returning(move |_| Ok(view(base, origin)));
    source
}

fn print_config() -> RunCommand {
    RunCommand {
        print_config: true,
        ..RunCommand::default()
    }
}

#[test]
fn no_mode_prints_the_branch_against_the_base_with_its_origin() {
    let check = RunCheck::new(Arc::new(source_with("develop", "env SMARTSA_BASE")));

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
    let check = RunCheck::new(Arc::new(source_with("main", "default")));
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
    let check = RunCheck::new(Arc::new(source_with("main", "default")));

    let outcome = check.run(&RunCommand::default());

    assert_eq!(outcome.exit, ExitCode::Passed);
    assert_eq!(outcome.stdout, "");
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
    let check = RunCheck::new(Arc::new(source));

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
    let check = RunCheck::new(Arc::new(source));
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
