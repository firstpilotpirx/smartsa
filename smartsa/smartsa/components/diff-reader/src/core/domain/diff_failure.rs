use std::path::Path;

/// Why the changes could not be read, as the `error:` and `hint:` texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffFailure {
    pub text: String,
    pub hint: String,
}

impl DiffFailure {
    fn new(text: String, hint: &str) -> Self {
        Self {
            text,
            hint: hint.to_owned(),
        }
    }

    /// A mode that reads git ran in `folder`, outside any repository.
    #[must_use]
    pub fn not_a_repository(folder: &Path) -> Self {
        Self::new(
            format!("not a git repository: {}", folder.display()),
            "run smartsa inside a git repository, or check a ready diff with --diff-file",
        )
    }

    /// A ref of the mode names no commit.
    #[must_use]
    pub fn unknown_ref(name: &str) -> Self {
        Self::new(
            format!("unknown ref {name}"),
            "name a branch, tag or commit of this repository",
        )
    }

    /// The `git` program is not on the PATH.
    #[must_use]
    pub fn git_missing() -> Self {
        Self::new(
            "git not found".to_owned(),
            "install git and put it on the PATH",
        )
    }

    /// A git command failed with `detail` on its error output.
    #[must_use]
    pub fn git_failed(command: &str, detail: &str) -> Self {
        Self::new(
            format!("git {command} failed: {detail}"),
            "run the same git command in the repository to see why",
        )
    }

    /// The diff names a file missing from the working tree.
    #[must_use]
    pub fn missing_file(path: &str) -> Self {
        Self::new(
            format!("the diff names {path}, which is missing from the working tree"),
            "run smartsa in the folder the paths of the diff start from",
        )
    }

    /// The diff file could not be read.
    #[must_use]
    pub fn unreadable_diff(path: &Path, detail: &str) -> Self {
        Self::new(
            format!("cannot read the diff file {}: {detail}", path.display()),
            "check the path given to --diff-file",
        )
    }

    /// An exclude glob does not compile.
    #[must_use]
    pub fn bad_exclude(key: &str, detail: &str) -> Self {
        Self {
            text: format!("the exclude glob at {key} does not compile: {detail}"),
            hint: format!(
                "fix {key}: a path glob where * stays in one folder and ** crosses folders"
            ),
        }
    }
}

#[cfg(test)]
#[path = "diff_failure_test.rs"]
mod diff_failure_test;
