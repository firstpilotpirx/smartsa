/// A changed file as another component hands it to the cutter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Repository-relative, with `/`.
    pub path: String,
    /// The text of the version the mode checks.
    pub text: String,
    /// The changed lines, 1-based.
    pub changed_lines: Vec<u32>,
    /// Every line counts as changed (the every-file mode).
    pub whole_file: bool,
    /// The text of the version the mode compares against; none for a new
    /// file or a mode with no such version.
    pub before_text: Option<String>,
    /// The messages of the commits that change the file; none in a mode with
    /// no commit.
    pub message: Option<String>,
}
