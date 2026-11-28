use super::UnifiedDiff;
use crate::core::domain::file_diff::{FileDiff, FileStatus};

fn file(path: &str, status: FileStatus, lines: &[u32]) -> FileDiff {
    FileDiff {
        path: path.to_owned(),
        status,
        lines: lines.to_vec(),
    }
}

fn changed(path: &str, lines: &[u32]) -> FileDiff {
    file(path, FileStatus::Changed, lines)
}

#[test]
fn the_added_lines_of_a_new_file_are_changed() {
    let text = "diff --git a/src/new.go b/src/new.go\n\
                new file mode 100644\n\
                index 0000000..1111111\n\
                --- /dev/null\n\
                +++ b/src/new.go\n\
                @@ -0,0 +1,3 @@\n\
                +package app\n\
                +\n\
                +func Run() {}\n";
    assert_eq!(
        UnifiedDiff::parse(text).files,
        [changed("src/new.go", &[1, 2, 3])]
    );
}

#[test]
fn the_changed_lines_are_the_new_side_of_each_hunk() {
    let text = "--- a/app.py\n\
                +++ b/app.py\n\
                @@ -4,2 +4,3 @@\n\
                -a\n\
                -b\n\
                +a\n\
                +b\n\
                +c\n\
                @@ -20 +21 @@\n\
                -x\n\
                +y\n";
    assert_eq!(
        UnifiedDiff::parse(text).files,
        [changed("app.py", &[4, 5, 6, 21])]
    );
}

#[test]
fn a_removal_marks_the_line_above_it() {
    let text = "--- a/app.py\n+++ b/app.py\n@@ -7,2 +6,0 @@\n-a\n-b\n";
    assert_eq!(UnifiedDiff::parse(text).files, [changed("app.py", &[6])]);
}

#[test]
fn a_removal_at_the_top_of_the_file_marks_line_one() {
    let text = "--- a/app.py\n+++ b/app.py\n@@ -1,2 +0,0 @@\n-a\n-b\n";
    assert_eq!(UnifiedDiff::parse(text).files, [changed("app.py", &[1])]);
}

#[test]
fn a_renamed_file_keeps_its_new_path() {
    let text = "diff --git a/old/a.py b/new/a.py\n\
                similarity index 90%\n\
                rename from old/a.py\n\
                rename to new/a.py\n\
                --- a/old/a.py\n\
                +++ b/new/a.py\n\
                @@ -3 +3 @@\n\
                -x\n\
                +y\n";
    assert_eq!(UnifiedDiff::parse(text).files, [changed("new/a.py", &[3])]);
}

#[test]
fn a_deleted_file_is_marked_deleted_under_its_old_path() {
    let text = "diff --git a/src/Gone.java b/src/Gone.java\n\
                deleted file mode 100644\n\
                --- a/src/Gone.java\n\
                +++ /dev/null\n\
                @@ -1,2 +0,0 @@\n\
                -class Gone {\n\
                -}\n";
    let files = UnifiedDiff::parse(text).files;
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0].path, "src/Gone.java");
    assert_eq!(files[0].status, FileStatus::Deleted);
}

#[test]
fn a_binary_file_is_marked_binary() {
    let text = "diff --git a/img/logo.png b/img/logo.png\n\
                index 1111111..2222222 100644\n\
                Binary files a/img/logo.png and b/img/logo.png differ\n";
    assert_eq!(
        UnifiedDiff::parse(text).files,
        [file("img/logo.png", FileStatus::Binary, &[])]
    );
}

#[test]
fn several_files_are_read_in_diff_order() {
    let text = "diff --git a/b.go b/b.go\n\
                --- a/b.go\n\
                +++ b/b.go\n\
                @@ -2 +2 @@\n\
                -x\n\
                +y\n\
                diff --git a/a.go b/a.go\n\
                --- a/a.go\n\
                +++ b/a.go\n\
                @@ -5 +5,2 @@\n\
                -x\n\
                +y\n\
                +z\n";
    assert_eq!(
        UnifiedDiff::parse(text).files,
        [changed("b.go", &[2]), changed("a.go", &[5, 6])]
    );
}

#[test]
fn hunk_lines_that_look_like_file_headers_stay_in_the_hunk() {
    let text = "--- a/q.sql\n\
                +++ b/q.sql\n\
                @@ -2 +2 @@\n\
                --- old comment\n\
                +++ new comment\n";
    assert_eq!(UnifiedDiff::parse(text).files, [changed("q.sql", &[2])]);
}

#[test]
fn a_patch_without_git_prefixes_is_read() {
    let text = "--- src/a.rs\t2026-01-01 10:00:00\n\
                +++ src/a.rs\t2026-01-02 10:00:00\n\
                @@ -1 +1 @@\n\
                -a\n\
                +b\n";
    assert_eq!(UnifiedDiff::parse(text).files, [changed("src/a.rs", &[1])]);
}

#[test]
fn an_empty_diff_has_no_files() {
    assert_eq!(UnifiedDiff::parse("").files, []);
}
