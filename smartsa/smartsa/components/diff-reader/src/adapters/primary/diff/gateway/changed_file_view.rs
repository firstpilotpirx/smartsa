/// One changed file as other components read it: its path from the
/// repository root with `/`, the text of the checked version, its changed
/// lines (1-based, sorted) and whether every line counts as changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFileView {
    pub path: String,
    pub text: String,
    pub changed_lines: Vec<u32>,
    pub whole_file: bool,
}
