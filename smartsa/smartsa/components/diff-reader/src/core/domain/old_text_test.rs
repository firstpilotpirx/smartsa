use super::rebuild;
use crate::core::domain::file_diff::Hunk;

fn hunk(new_start: u32, new_count: u32, old_lines: &[&str]) -> Hunk {
    Hunk {
        new_start,
        new_count,
        old_lines: old_lines.iter().map(|line| (*line).to_owned()).collect(),
    }
}

#[test]
fn one_hunk_puts_back_its_old_lines() {
    let text = "fn run() {\n    next();\n}\n";
    let old = rebuild(text, &[hunk(2, 1, &["    old();"])]);
    assert_eq!(old, "fn run() {\n    old();\n}\n");
}

#[test]
fn a_hunk_with_context_lines_keeps_them() {
    let text = "a\nB\nc\n";
    let old = rebuild(text, &[hunk(1, 3, &["a", "b", "c"])]);
    assert_eq!(old, "a\nb\nc\n");
}

#[test]
fn two_hunks_are_put_back_in_place() {
    let text = "one\nTWO\nthree\nfour\nFIVE\nSIX\n";
    let old = rebuild(text, &[hunk(2, 1, &["two"]), hunk(5, 2, &["five"])]);
    assert_eq!(old, "one\ntwo\nthree\nfour\nfive\n");
}

#[test]
fn a_pure_addition_is_taken_out() {
    let text = "a\nnew\nb\n";
    let old = rebuild(text, &[hunk(2, 1, &[])]);
    assert_eq!(old, "a\nb\n");
}

#[test]
fn a_pure_removal_is_put_back_after_the_line_above_it() {
    let text = "a\nd\n";
    let old = rebuild(text, &[hunk(1, 0, &["b", "c"])]);
    assert_eq!(old, "a\nb\nc\nd\n");
}

#[test]
fn a_removal_at_the_top_is_put_back_first() {
    let text = "c\n";
    let old = rebuild(text, &[hunk(0, 0, &["a", "b"])]);
    assert_eq!(old, "a\nb\nc\n");
}
