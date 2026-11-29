/// One changed file to cut: its path from the repository root with `/`, the
/// text of the checked version, its changed lines (1-based, sorted), whether
/// every line counts as changed, the text of the version before the change
/// (`None` when there is none) and the messages of the mode's commits that
/// change it (`None` when there are none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub text: String,
    pub changed_lines: Vec<u32>,
    pub whole_file: bool,
    pub before_text: Option<String>,
    pub message: Option<String>,
}
