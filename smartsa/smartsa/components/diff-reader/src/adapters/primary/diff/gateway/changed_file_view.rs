/// One changed file as other components read it: its path from the
/// repository root with `/`, the text of the checked version, its changed
/// lines (1-based, sorted; none for a pure rename), whether every line counts
/// as changed, the text of the version before the change (`None` when there
/// is none), the messages of the mode's commits that change it, oldest
/// first, separated by a blank line (`None` when there are none), and its
/// path before a rename (`None` when it was not renamed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFileView {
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
pub struct ChangedFilesView {
    pub files: Vec<ChangedFileView>,
    pub deleted: Vec<String>,
}
