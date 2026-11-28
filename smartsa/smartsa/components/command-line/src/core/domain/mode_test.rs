use super::Mode;

#[test]
fn base_names_the_branch() {
    let mode = Mode::Base {
        base: "develop".into(),
    };
    assert_eq!(mode.text(), "branch against develop");
}

#[test]
fn range_names_both_refs() {
    let mode = Mode::Range {
        from: "v0.1.0".into(),
        to: "v0.2.0".into(),
    };
    assert_eq!(mode.text(), "range v0.1.0..v0.2.0");
}

#[test]
fn diff_file_names_the_path() {
    let mode = Mode::DiffFile {
        path: "changes.diff".into(),
    };
    assert_eq!(mode.text(), "diff file changes.diff");
}

#[test]
fn modes_without_values_have_fixed_texts() {
    let cases = [
        (Mode::Uncommitted, "uncommitted changes"),
        (Mode::Staged, "staged changes"),
        (Mode::Unstaged, "unstaged changes"),
        (Mode::LastCommit, "the last commit"),
        (Mode::Stdin, "diff from standard input"),
        (Mode::All, "every file"),
    ];
    for (mode, text) in cases {
        assert_eq!(mode.text(), text, "{mode:?}");
    }
}
