/// One changed file to cut: its path from the repository root with `/`, the
/// text of the checked version, its changed lines (1-based, sorted), whether
/// every line counts as changed, the text of the version before the change
/// (`None` when there is none) and the messages of the mode's commits that
/// change it (`None` when there are none), and its path before a rename
/// (`None` when it was not renamed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub text: String,
    pub changed_lines: Vec<u32>,
    pub whole_file: bool,
    pub before_text: Option<String>,
    pub message: Option<String>,
    pub old_path: Option<String>,
}

/// The changed files of a mode by path, and the paths of the files a diff
/// deletes, sorted; excluded files are in neither.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangedFiles {
    pub files: Vec<ChangedFile>,
    pub deleted: Vec<String>,
}
