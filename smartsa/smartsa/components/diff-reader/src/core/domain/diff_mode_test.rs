use std::path::PathBuf;

use super::DiffMode;

#[test]
fn every_git_mode_needs_git() {
    let modes = [
        DiffMode::Branch {
            base: "main".into(),
        },
        DiffMode::Range {
            from: "a".into(),
            to: "b".into(),
        },
        DiffMode::Uncommitted,
        DiffMode::Staged,
        DiffMode::Unstaged,
        DiffMode::LastCommit,
        DiffMode::AllFiles,
    ];
    for mode in modes {
        assert!(mode.needs_git(), "{mode:?}");
    }
}

#[test]
fn a_ready_diff_needs_no_git() {
    let file = DiffMode::DiffFile {
        path: PathBuf::from("change.diff"),
    };
    let stdin = DiffMode::Stdin {
        text: String::new(),
    };
    assert!(!file.needs_git());
    assert!(!stdin.needs_git());
}
