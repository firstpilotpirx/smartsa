use std::path::Path;

use super::DiffFailure;

fn assert_names(failure: &DiffFailure, part: &str) {
    assert!(failure.text.contains(part), "{failure:?}");
    assert!(!failure.hint.is_empty(), "{failure:?}");
}

#[test]
fn outside_a_repository_names_the_folder() {
    let failure = DiffFailure::not_a_repository(Path::new("/work/plain"));
    assert_names(&failure, "not a git repository: /work/plain");
}

#[test]
fn an_unknown_ref_names_the_ref() {
    assert_names(&DiffFailure::unknown_ref("develop"), "unknown ref develop");
}

#[test]
fn a_missing_git_says_so() {
    assert_names(&DiffFailure::git_missing(), "git not found");
}

#[test]
fn a_failed_git_command_names_the_command_and_its_reason() {
    let failure = DiffFailure::git_failed("diff", "fatal: bad object");
    assert_names(&failure, "git diff failed: fatal: bad object");
}

#[test]
fn a_missing_file_names_the_file() {
    assert_names(&DiffFailure::missing_file("src/app.go"), "src/app.go");
}

#[test]
fn an_unreadable_diff_names_the_diff_file() {
    let failure = DiffFailure::unreadable_diff(Path::new("change.diff"), "not found");
    assert_names(&failure, "change.diff");
}

#[test]
fn a_bad_exclude_glob_names_its_key_in_the_text_and_the_hint() {
    let failure = DiffFailure::bad_exclude("settings.exclude_paths[1]", "unclosed class");
    assert_names(&failure, "settings.exclude_paths[1]");
    assert!(
        failure.hint.contains("settings.exclude_paths[1]"),
        "{failure:?}"
    );
}
