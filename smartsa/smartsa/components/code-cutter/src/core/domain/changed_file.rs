/// A changed file with its text and changed lines, as the cutter reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    /// Repository-relative, with `/`.
    pub path: String,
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

impl ChangedFile {
    /// The number of lines of the text.
    #[must_use]
    pub fn line_count(&self) -> u32 {
        u32::try_from(self.text.lines().count()).unwrap_or(u32::MAX)
    }

    /// The changed lines in order, each once, within the text: every line
    /// for a whole file.
    #[must_use]
    pub fn changed(&self) -> Vec<u32> {
        let count = self.line_count();
        if self.whole_file {
            return (1..=count).collect();
        }
        let mut lines: Vec<u32> = self
            .changed_lines
            .iter()
            .copied()
            .filter(|line| (1..=count).contains(line))
            .collect();
        lines.sort_unstable();
        lines.dedup();
        lines
    }

    /// The last part of the path.
    #[must_use]
    pub fn base_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// The text of lines `first` to `last`, both included, joined by `\n`.
    #[must_use]
    pub fn lines_text(&self, first: u32, last: u32) -> String {
        lines_of(&self.text, first, last)
    }
}

/// The text of lines `first` to `last` of `text`, both included, joined by
/// `\n`.
#[must_use]
pub fn lines_of(text: &str, first: u32, last: u32) -> String {
    let skip = usize::try_from(first.saturating_sub(1)).unwrap_or(usize::MAX);
    let take = usize::try_from(last.saturating_sub(first).saturating_add(1)).unwrap_or(0);
    text.lines()
        .skip(skip)
        .take(take)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
#[path = "changed_file_test.rs"]
mod changed_file_test;
