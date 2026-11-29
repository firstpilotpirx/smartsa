use super::file_diff::{FileDiff, FileStatus, Hunk};
use super::line_range::LineRange;

const OLD_FILE: &str = "--- ";
const NEW_FILE: &str = "+++ ";
const HUNK: &str = "@@ ";
const BINARY: &str = "Binary files ";
const FILE_HEADER: &str = "diff ";
const RENAME_FROM: &str = "rename from ";
const RENAME_TO: &str = "rename to ";
const DEV_NULL: &str = "/dev/null";
const OLD_PREFIX: &str = "a/";
const NEW_PREFIX: &str = "b/";

/// A unified diff as its files with their changed lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnifiedDiff {
    pub files: Vec<FileDiff>,
}

impl UnifiedDiff {
    /// Reads the files of `text` in diff order: the new path of each
    /// `+++` line (the old one for `+++ /dev/null`), the old path of its
    /// `---` line, `Binary files … differ` lines, and the new-side lines and
    /// old-side text of each `@@` hunk. A pure rename (`rename from` and
    /// `rename to` lines, no `+++` line) is a changed file with no lines; a
    /// file with no `+++`, rename or binary line (a mode change) is not listed.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut parser = Parser::default();
        text.lines().for_each(|line| parser.line(line));
        let mut files = parser.files;
        for file in &mut files {
            file.lines.sort_unstable();
            file.lines.dedup();
        }
        Self { files }
    }
}

/// The parse state: the files so far, the old path of the file being read,
/// its `rename from` path, whether its rename is already listed, and the
/// hunk lines still to come on each side.
#[derive(Default)]
struct Parser {
    files: Vec<FileDiff>,
    old_path: Option<String>,
    rename_from: Option<String>,
    renamed: bool,
    old_left: u32,
    new_left: u32,
}

impl Parser {
    fn line(&mut self, line: &str) {
        if self.old_left > 0 || self.new_left > 0 {
            self.body(line);
        } else if let Some(rest) = line.strip_prefix(OLD_FILE) {
            self.old_path = Some(path_of(rest, OLD_PREFIX));
        } else if let Some(rest) = line.strip_prefix(NEW_FILE) {
            let file = new_file(rest, self.old_path.take());
            self.replace_rename();
            self.files.push(file);
        } else if let Some(rest) = line.strip_prefix(HUNK) {
            self.hunk(rest);
        } else if let Some(rest) = line.strip_prefix(BINARY) {
            if let Some(file) = binary_file(rest) {
                self.replace_rename();
                self.files.push(file);
            }
        } else if let Some(rest) = line.strip_prefix(RENAME_FROM) {
            self.rename_from = Some(rest.trim_end().to_owned());
        } else if let Some(rest) = line.strip_prefix(RENAME_TO) {
            let old_path = self.rename_from.take();
            self.files.push(file_diff(
                rest.trim_end().to_owned(),
                old_path,
                FileStatus::Changed,
            ));
            self.renamed = true;
        } else if line.starts_with(FILE_HEADER) {
            self.old_path = None;
            self.rename_from = None;
            self.renamed = false;
        }
    }

    /// Drops the listed rename of the file being read: its `+++` or binary
    /// line lists it in full.
    fn replace_rename(&mut self) {
        if self.renamed {
            self.files.pop();
            self.renamed = false;
        }
    }

    /// A line inside a hunk: counts it against the side it belongs to and
    /// keeps an old-side line in the hunk.
    fn body(&mut self, line: &str) {
        match line.as_bytes().first() {
            Some(b'-') => {
                self.old_left = self.old_left.saturating_sub(1);
                self.keep_old(line.get(1..).unwrap_or_default());
            }
            Some(b'+') => self.new_left = self.new_left.saturating_sub(1),
            Some(b'\\') => {}
            _ => {
                self.old_left = self.old_left.saturating_sub(1);
                self.new_left = self.new_left.saturating_sub(1);
                self.keep_old(line.get(1..).unwrap_or_default());
            }
        }
    }

    fn keep_old(&mut self, line: &str) {
        let hunk = self.files.last_mut().and_then(|file| file.hunks.last_mut());
        if let Some(hunk) = hunk {
            hunk.old_lines.push(line.to_owned());
        }
    }

    fn hunk(&mut self, rest: &str) {
        let Some(header) = HunkHeader::parse(rest) else {
            return;
        };
        self.old_left = header.old_count;
        self.new_left = header.new_count;
        if let Some(file) = self.files.last_mut() {
            let range = LineRange::from_hunk(header.new_start, header.new_count);
            file.lines.extend(range.lines());
            file.hunks.push(Hunk {
                new_start: header.new_start,
                new_count: header.new_count,
                old_lines: Vec::new(),
            });
        }
    }
}

/// The numbers of `@@ -a,b +c,d @@`; a missing count is 1.
struct HunkHeader {
    old_count: u32,
    new_start: u32,
    new_count: u32,
}

impl HunkHeader {
    fn parse(rest: &str) -> Option<Self> {
        let mut parts = rest.split_whitespace();
        let old = parts.next()?.strip_prefix('-')?;
        let new = parts.next()?.strip_prefix('+')?;
        let (_, old_count) = side(old)?;
        let (new_start, new_count) = side(new)?;
        Some(Self {
            old_count,
            new_start,
            new_count,
        })
    }
}

fn side(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

/// The path of a `---` or `+++` line: up to a tab (a timestamp follows),
/// without the git prefix of that side.
fn path_of(rest: &str, prefix: &str) -> String {
    let path = rest.split('\t').next().unwrap_or_default().trim_end();
    path.strip_prefix(prefix).unwrap_or(path).to_owned()
}

fn new_file(rest: &str, old_path: Option<String>) -> FileDiff {
    let path = path_of(rest, NEW_PREFIX);
    let old_path = old_path.filter(|old| old != DEV_NULL);
    if path == DEV_NULL {
        file_diff(
            old_path.clone().unwrap_or_default(),
            old_path,
            FileStatus::Deleted,
        )
    } else {
        file_diff(path, old_path, FileStatus::Changed)
    }
}

fn file_diff(path: String, old_path: Option<String>, status: FileStatus) -> FileDiff {
    FileDiff {
        path,
        old_path,
        status,
        lines: Vec::new(),
        hunks: Vec::new(),
    }
}

/// The file of `a/<old> and b/<new> differ`.
fn binary_file(rest: &str) -> Option<FileDiff> {
    let (old, new) = rest.strip_suffix(" differ")?.rsplit_once(" and ")?;
    let old_path = Some(path_of(old, OLD_PREFIX)).filter(|old| old != DEV_NULL);
    Some(if new == DEV_NULL {
        file_diff(
            old_path.clone().unwrap_or_default(),
            old_path,
            FileStatus::Deleted,
        )
    } else {
        file_diff(path_of(new, NEW_PREFIX), old_path, FileStatus::Binary)
    })
}

#[cfg(test)]
#[path = "unified_diff_test.rs"]
mod unified_diff_test;
