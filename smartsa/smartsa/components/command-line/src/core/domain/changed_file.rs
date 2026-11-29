/// A changed file of the run, with the text of the version the mode checks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangedFile {
    /// The path relative to the repository (or the current folder), with `/`.
    pub path: String,
    pub text: String,
    /// The changed lines, 1-based and sorted.
    pub changed_lines: Vec<u32>,
    /// Every line counts as changed (the every-file mode).
    pub whole_file: bool,
    /// The file's text before the change; none for a new file or a mode
    /// with nothing to compare against.
    pub before_text: Option<String>,
    /// The commit messages of the mode that touch the file; none in the
    /// working-tree modes and for a ready diff.
    pub message: Option<String>,
    /// The path before a rename or a move; `None` when the path did not change.
    pub old_path: Option<String>,
}

/// What a check mode changed: the files with text, and the paths of the
/// deleted files, excluded paths dropped from both.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangedFiles {
    pub files: Vec<ChangedFile>,
    /// Repository-relative, sorted.
    pub deleted: Vec<String>,
}
