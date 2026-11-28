/// A changed file of the run, with the text of the version the mode checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    /// The path relative to the repository (or the current folder), with `/`.
    pub path: String,
    pub text: String,
    /// The changed lines, 1-based and sorted.
    pub changed_lines: Vec<u32>,
    /// Every line counts as changed (the every-file mode).
    pub whole_file: bool,
}
