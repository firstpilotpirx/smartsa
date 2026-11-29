use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use diff_reader::core::application::diff_source::DiffSource;
use diff_reader::core::application::read_changes::ReadChanges;
use diff_reader::core::application::read_worktree_file::ReadWorktreeFile;
use diff_reader::core::application::repository_root::RepositoryRoot;
use diff_reader::core::application::text_source::TextSource;
use diff_reader::core::domain::diff_failure::DiffFailure;
use diff_reader::core::domain::diff_mode::DiffMode;
use diff_reader::core::domain::revision::Revision;
use diff_reader::core::domain::source_diff::{DiffContent, SourceDiff};
use diff_reader::{ChangedFileView, DiffError, DiffGateway, DiffModeSpec, DiffRequest};

/// The text of a changed file: one method whose second line changed.
const METHOD: &str = "func Run() {\n    next();\n}\n";

/// The changes as git would show them: a unified diff and, for the
/// uncommitted mode, the untracked paths.
struct FakeDiff {
    patch: String,
    untracked: Vec<String>,
}

impl DiffSource for FakeDiff {
    fn diff(&self, cwd: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
        let untracked = if *mode == DiffMode::Uncommitted {
            self.untracked.clone()
        } else {
            Vec::new()
        };
        Ok(SourceDiff {
            content: DiffContent::Patch {
                text: self.patch.clone(),
                untracked,
            },
            revision: Revision::Commit {
                root: cwd.to_path_buf(),
                commit: "HEAD".into(),
            },
        })
    }
}

/// The source of a ready diff, never asked in a git mode.
struct NoDiff;

impl DiffSource for NoDiff {
    fn diff(&self, _cwd: &Path, _mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
        Err(DiffFailure::git_failed(
            "none",
            "the ready-diff source was asked",
        ))
    }
}

/// The text of each file at the commit, by path.
struct FakeText(BTreeMap<String, String>);

impl TextSource for FakeText {
    fn text(&self, _revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, DiffFailure> {
        Ok(self.0.get(path).map(|text| text.clone().into_bytes()))
    }
}

/// No repository: the slice never reads a working-tree file.
struct NoRoot;

impl RepositoryRoot for NoRoot {
    fn top_level(&self, _cwd: &Path) -> Option<PathBuf> {
        None
    }
}

/// One scenario: the commit's diff, the file texts, the excludes, the result.
#[derive(Debug, Default, cucumber::World)]
pub struct DiffWorld {
    patch: String,
    untracked: Vec<String>,
    texts: BTreeMap<String, String>,
    exclude: Vec<String>,
    /// The file the scenario expects in the output.
    pub other: Option<String>,
    /// The file the scenario expects to be dropped.
    pub dropped: Option<String>,
    result: Option<Result<Vec<ChangedFileView>, DiffError>>,
}

impl DiffWorld {
    pub fn exclude_folder(&mut self, folder: &str) {
        self.exclude.push(format!("**/{folder}/**"));
    }

    /// A change of line 2 of the method in `path`.
    pub fn change(&mut self, path: &str) {
        write!(
            self.patch,
            "diff --git a/{path} b/{path}\n\
             --- a/{path}\n\
             +++ b/{path}\n\
             @@ -2 +2 @@\n\
             -    old();\n\
             +    next();\n"
        )
        .expect("text is written to a string");
        self.texts.insert(path.to_owned(), METHOD.to_owned());
    }

    /// The removal of the whole file `path`.
    pub fn delete(&mut self, path: &str) {
        write!(
            self.patch,
            "diff --git a/{path} b/{path}\n\
             deleted file mode 100644\n\
             --- a/{path}\n\
             +++ /dev/null\n\
             @@ -1,3 +0,0 @@\n\
             -class Gone {{\n\
             -  void run() {{}}\n\
             -}}\n"
        )
        .expect("text is written to a string");
    }

    /// An untracked file `path` of one function.
    pub fn untracked(&mut self, path: &str) {
        self.untracked.push(path.to_owned());
        self.texts.insert(path.to_owned(), METHOD.to_owned());
    }

    /// Reads the changes of `mode` through the gateway.
    pub fn read(&mut self, mode: DiffModeSpec) {
        let changes = ReadChanges::new(
            Box::new(FakeDiff {
                patch: self.patch.clone(),
                untracked: self.untracked.clone(),
            }),
            Box::new(NoDiff),
            Box::new(FakeText(self.texts.clone())),
        );
        let request = DiffRequest {
            cwd: PathBuf::from("/repo"),
            mode,
            exclude_paths: self.exclude.clone(),
        };
        let worktree =
            ReadWorktreeFile::new(Box::new(NoRoot), Box::new(FakeText(self.texts.clone())));
        self.result = Some(DiffGateway::new(changes, worktree).read(&request));
    }

    /// The files of the output with changed lines; fails the step when the
    /// read failed.
    pub fn listed(&self) -> Vec<String> {
        match self.result.as_ref().expect("the dry run ran") {
            Ok(files) => files
                .iter()
                .filter(|file| !file.changed_lines.is_empty())
                .map(|file| file.path.clone())
                .collect(),
            Err(error) => panic!(
                "the dry run failed: error: {} / hint: {}",
                error.text(),
                error.hint()
            ),
        }
    }
}
